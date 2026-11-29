"""Run the markdown/link test cases against the Python checkers."""

import contextlib
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import inspect_links  # noqa: E402
import inspect_markdown  # noqa: E402


CASES_DIRECTORY = Path(__file__).with_name("cases")
RECENT_FILES_CASE = Path(__file__).with_name("recent_files.json")


def cases():
    for path in sorted(CASES_DIRECTORY.glob("*.md")):
        documents = path.read_text().split("\n---\n")
        metadata = json.loads(documents[0])
        filenames = metadata["files"]
        if len(filenames) != len(documents) - 1:
            raise ValueError(
                f"{path}: expected {len(filenames)} Markdown documents, "
                f"found {len(documents) - 1}"
            )
        yield path, metadata, list(zip(filenames, documents[1:]))


@contextlib.contextmanager
def working_directory(path):
    previous = Path.cwd()
    os.chdir(path)
    try:
        yield
    finally:
        os.chdir(previous)


class ValidationContractTests(unittest.TestCase):
    maxDiff = None

    def test_cases(self):
        for path, metadata, files in cases():
            with self.subTest(case=path.stem), tempfile.TemporaryDirectory() as directory:
                directory = Path(directory)
                for filename, text in files:
                    (directory / filename).write_text(text)
                filenames = [filename for filename, _text in files]
                with working_directory(directory):
                    links = inspect_links.inspect_files(filenames)
                    for filename in filenames:
                        html = inspect_markdown.render_file(filename)
                        inspect_markdown.check_tags(html, filename)
                errors, warnings = inspect_links.diagnostics.drain_errors_and_warnings()
                if "links" in metadata:
                    self.assertEqual(links, metadata["links"])
                self.assertEqual(errors, metadata.get("errors", []))
                self.assertEqual(warnings, metadata.get("warnings", []))

    def test_recent_files_are_ordered_by_filename_across_directories(self):
        case = json.loads(RECENT_FILES_CASE.read_text())
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            directories = []
            for directory_case in case["directories"]:
                directory = root / directory_case["name"]
                directory.mkdir()
                directories.append(directory)
                for filename in directory_case["files"]:
                    (directory / filename).write_text("")

            paths = inspect_links.get_recent_files(
                ":".join(map(str, directories)), case["count"]
            )
            relative_paths = [
                Path(path).relative_to(root).as_posix() for path in paths
            ]
            self.assertEqual(relative_paths, case["expected"])


if __name__ == "__main__":
    unittest.main()
