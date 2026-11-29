use crate::validation::{self, Inspection, Report};
use anyhow::{Context, Result, anyhow, ensure};
use clap::Parser;
use gix::{ObjectId, Repository};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Parser)]
pub struct Args {
    /// Repository containing the newsletter files to inspect.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    /// The event's base SHA when checking a pull request merge commit.
    #[arg(long)]
    base: Option<ObjectId>,
    /// Reject new links in the Project/Tooling Updates section.
    #[arg(long, requires = "base")]
    deny_project_tooling_links: bool,
    /// Write separate link and Markdown reports for the comment job.
    #[arg(long)]
    output_dir: Option<PathBuf>,
}

pub(crate) fn run(args: Args) -> Result<()> {
    let repo = gix::discover(&args.repo).context("open newsletter repository")?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| anyhow!("newsletter repository needs a worktree"))?
        .canonicalize()
        .context("resolve the newsletter worktree")?;
    let content = checked_directory(&workdir, "content")?;
    let draft = checked_directory(&workdir, "draft")?;
    let paths = format!("{}:{}", content.display(), draft.display());

    let link_files = validation::recent_files(&paths, 25)?;
    let mut links = validation::inspect_files_with_policy(
        &link_files,
        Inspection::Links,
        args.deny_project_tooling_links,
    )?;
    if let Some(base) = args.base {
        let baseline = inspect_base_links(
            &repo,
            &workdir,
            base,
            &link_files,
            args.deny_project_tooling_links,
        )?;
        remove_existing_diagnostics(&mut links.errors, &baseline.errors);
        remove_existing_diagnostics(&mut links.warnings, &baseline.warnings);
    }

    let markdown_files = validation::recent_files(&paths, 5)?;
    let markdown = validation::inspect_files_with(&markdown_files, Inspection::Markdown)?;

    write_report(
        "link",
        "inspect-links-pr.txt",
        &links,
        args.output_dir.as_deref(),
    )?;
    write_report(
        "markdown",
        "inspect-markdown-pr.txt",
        &markdown,
        args.output_dir.as_deref(),
    )?;
    let errors = links.errors.len() + markdown.errors.len();
    ensure!(errors == 0, "CI validation found {errors} error(s)");
    Ok(())
}

fn checked_directory(workdir: &Path, name: &str) -> Result<PathBuf> {
    let path = workdir.join(name);
    let metadata = fs::symlink_metadata(&path)
        .with_context(|| format!("inspect newsletter directory {}", path.display()))?;
    ensure!(
        metadata.is_dir(),
        "{} must be a real directory",
        path.display()
    );
    Ok(path)
}

fn inspect_base_links(
    repo: &Repository,
    workdir: &Path,
    base: ObjectId,
    files: &[PathBuf],
    deny_project_tooling_links: bool,
) -> Result<Report> {
    let tree = repo
        .find_commit(base)
        .with_context(|| format!("find PR base commit {base}"))?
        .tree()
        .with_context(|| format!("read tree for PR base commit {base}"))?;
    let mut named_texts = Vec::new();
    for path in files {
        let relative = path.strip_prefix(workdir)?;
        let Some(entry) = tree
            .lookup_entry_by_path(relative)
            .with_context(|| format!("find {} in PR base tree", relative.display()))?
        else {
            continue;
        };
        let mut blob = entry
            .object()?
            .try_into_blob()
            .with_context(|| format!("{} is not a file in the PR base tree", relative.display()))?;
        let text = String::from_utf8(blob.take_data())
            .with_context(|| format!("decode {} from PR base as UTF-8", relative.display()))?;
        named_texts.push((path.display().to_string(), text));
    }
    Ok(validation::inspect_named_texts_with(
        &named_texts,
        Inspection::Links,
        deny_project_tooling_links,
    ))
}

fn remove_existing_diagnostics(current: &mut Vec<String>, baseline: &[String]) {
    let mut counts = HashMap::new();
    for message in baseline {
        *counts.entry(message.as_str()).or_insert(0) += 1;
    }
    current.retain(|message| match counts.get_mut(message.as_str()) {
        Some(count) if *count > 0 => {
            *count -= 1;
            false
        }
        _ => true,
    });
}

fn write_report(
    section: &str,
    filename: &str,
    report: &Report,
    output_dir: Option<&Path>,
) -> Result<()> {
    let mut output = String::new();
    for (level, messages) in [("error", &report.errors), ("warning", &report.warnings)] {
        for message in messages {
            for line in message.lines() {
                let mut sanitized = String::new();
                for character in line.chars() {
                    if character.is_control() {
                        sanitized.extend(character.escape_default());
                    } else {
                        sanitized.push(character);
                    }
                }
                println!("{section} {level}: {sanitized}");
                output.push_str(&format!("{level}: {sanitized}\n"));
            }
        }
    }
    if let Some(directory) = output_dir {
        fs::create_dir_all(directory)?;
        let path = directory.join(filename);
        fs::write(&path, output).with_context(|| format!("write {}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_subtracts_occurrences() {
        let mut current = vec!["repeat".into(), "new".into(), "repeat".into()];
        remove_existing_diagnostics(&mut current, &["repeat".into()]);
        assert_eq!(current, ["new", "repeat"]);
    }

    #[cfg(unix)]
    #[test]
    fn newsletter_directories_cannot_be_symlinks() {
        let root = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(".", root.path().join("content")).unwrap();
        assert!(checked_directory(root.path(), "content").is_err());
    }
}
