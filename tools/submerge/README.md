# Submerge

Aggregate one-link TWiR submission PRs into a local multi-parent merge commit.

## Workflow

First you'll want to install submerge:

```
# (from your this-week-in-rust git checkout)
git remote update
cargo install --path tools/submerge
```

If you don't have a `GITHUB_TOKEN` in your environment, get one from [here](https://github.com/settings/personal-access-tokens/new).
It only needs "Pulic Repository" access and you don't need to add any permissions. This is used for fetching
the this-week-in-rust repository content with higher rate limits.

```
export GITHUB_TOKEN=<your token from github>
```

### Start a clean branch from main

```
git switch -c $(date +%Y-%m-%d)-links origin/main
```

### Fetch the current open community links PRs

```
submerge fetch
```

This will print a list of PRs which are being placed into your local draft copy, as well as the PRs which are not (and a reason for each of the latter).

Note this only fetches PRs which add a single community link and are passing CI. If other cases become common we could extend this!

### Edit the draft to reorder, remove, or adjust submissions
Keep the comment metadata attached to each link as you move/edit. The metadata itself shouldn't be edited.

Deleting a link and its metadata will result in that PR being untouched by later steps (i.e. you will want to manually go respond to or close that PR).

### Run the usual checks

Review the content manually, then run the Rust validation tool:

```
submerge check --show-warnings
```

By default this runs all checks. Use `submerge check links` or
`submerge check markdown` to run only one group.

`submerge merge` runs the same checks on the draft after removing PR metadata and refuses to create
a merge commit if it finds errors.

On GitHub, Correctness Checks runs for PRs targeting main and on pushes to main.
The read-only job builds from trusted source before loading PR files as data.
For PRs it compares link diagnostics with the event's exact base commit, applies
the Project/Tooling restriction to authors without write access, and reports
draft-template edits as warnings. A separate job publishes the status on the PR
head and comments on diagnostics without checking out the PR. The repository's
Actions event policy must allow `pull_request_target`.

### Create the merge commit

```
submerge merge
```

This will create a single commit which merges all the PRs still in the draft together. 

### Open a PR from your branch

Merging this PR will close all the submission PRs which you left in the draft.
