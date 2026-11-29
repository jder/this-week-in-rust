# Validation contract

The files in `cases/` are test cases for markdown and link validation in `inspect_markdown.py` and `inspect_links.py`.

You can run it against those implementations like so:

```
python3 -m unittest discover -s tools/validation_tests -p 'test_*.py'
```

Each case is a multi-document Markdown file. Its first document is JSON metadata with an ordered `files` list and expected diagnostics. Each remaining document supplies the contents of one virtual file named by the corresponding entry in `files`. An optional `links` field checks the ordered normalized links. The standalone `---` line is reserved as the document separator.

The fixtures include direct behavior cases and historical regressions.
`recent_files.json` exercises ordering across directories. Run the production
inspection commands separately to check the current newsletter content.

The Rust tests run the same cases in `cases/`. Cases in `rust_cases/` exercise
Rust-specific editorial checks.
