"""🧪 Checks the Remodel Pages handoff using isolated static build fixtures."""

from html.parser import HTMLParser
from pathlib import Path
import json
import shutil
import subprocess
import sys
import tempfile
import unittest


class PageLinks(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attributes):
        if tag == "a":
            self.links.append(dict(attributes)["href"])


class PagesPublication(unittest.TestCase):
    def setUp(self):
        ticket = Path(__file__).parent
        generated = ticket / "🗑️generated"
        generated.mkdir(exist_ok=True)
        directory = tempfile.TemporaryDirectory(dir=generated)
        self.addCleanup(directory.cleanup)
        self.site = Path(directory.name) / "build"
        self.target = Path(directory.name) / "target"
        (self.site / "assets").mkdir(parents=True)
        self.target.mkdir(parents=True)
        self.script = ticket / "🐍️site-publish.py"
        (self.site / "index.html").write_text(
            '<!doctype html><html><head><title>OS</title>'
            '<script type="module" src="./assets/editor.js"></script>'
            '</head><body></body></html>', encoding="utf-8"
        )
        (self.site / "assets" / "editor.js").write_text("export {};", encoding="utf-8")
        (self.target / "README.md").write_text("Release checkout", encoding="utf-8")
        (self.target / "notes.md").write_text("Authored content", encoding="utf-8")

    def publish(self):
        return subprocess.run(
            [sys.executable, "-I", self.script, self.site, self.target],
            capture_output=True, text=True, encoding="utf-8"
        )

    def test_publishes_rooted_missing_page_and_preserves_authored_content(self):
        result = self.publish()
        self.assertEqual(result.returncode, 0, result.stderr)
        links = PageLinks()
        links.feed((self.target / "404.html").read_text(encoding="utf-8"))
        self.assertEqual(links.links, ["/", "/"])
        self.assertIn("./assets/editor.js", (self.target / "index.html").read_text(encoding="utf-8"))
        self.assertEqual((self.target / "notes.md").read_text(encoding="utf-8"), "Authored content")
        self.assertEqual((self.target / "README.md").read_text(encoding="utf-8"), "Release checkout")
        self.assertEqual((self.target / "CNAME").read_text(encoding="utf-8").strip(), "remodel.semio-tech.com")
        self.assertTrue((self.target / ".nojekyll").is_file())

    def test_staging_scope_matches_paths_fixture(self):
        cases = json.loads(self.script.with_name("🧫️pages-staging-scope.json").read_bytes())
        base = self.site.parent
        for index, case in enumerate(cases):
            with self.subTest(case=case["name"]):
                scope = base / str(index)

                def fixture_path(value):
                    return self.script if value.startswith("../") else scope / value

                source = fixture_path(case["source"])
                target = fixture_path(case["target"])
                if source != self.script:
                    shutil.copytree(self.site, source)
                for repository in case["repositories"]:
                    (scope / repository / ".git").mkdir(parents=True)
                result = subprocess.run(
                    [sys.executable, "-I", self.script, source, target],
                    capture_output=True, text=True, encoding="utf-8"
                )
                if case["accepted"]:
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertTrue((target / "index.html").is_file())
                    self.assertFalse((target / ".git").exists())
                else:
                    self.assertNotEqual(result.returncode, 0, result.stdout)
                    self.assertRegex(result.stderr, "inside this ticket|use verification and install|must be distinct")

    def test_refuses_a_repository_target_before_writing(self):
        (self.target / ".git").mkdir()
        index = self.target / "index.html"
        index.write_text("Current published release", encoding="utf-8")
        result = self.publish()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("verification and install", result.stderr)
        self.assertEqual(index.read_text(encoding="utf-8"), "Current published release")
        self.assertFalse((self.target / "assets").exists())

    def test_missing_entry_asset_refuses_to_replace_the_previous_page(self):
        old_page = self.target / "index.html"
        old_page.write_text("Published release", encoding="utf-8")
        (self.site / "assets" / "editor.js").unlink()
        result = self.publish()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("assets/editor.js", result.stderr)
        self.assertEqual(old_page.read_text(encoding="utf-8"), "Published release")

    def test_prepared_site_is_a_repeatable_publication_input(self):
        candidate = self.target
        initial = self.publish()
        self.assertEqual(initial.returncode, 0, initial.stderr)
        self.site = candidate
        self.target = candidate.parent / "republished"
        self.target.mkdir(parents=True)
        repeated = self.publish()
        self.assertEqual(repeated.returncode, 0, repeated.stderr)
        for name in ("index.html", "404.html", "🌐️.html", "CNAME", ".nojekyll", "assets/editor.js"):
            self.assertEqual((self.target / name).read_bytes(), (candidate / name).read_bytes(), name)

    def test_omits_design_sources_and_retains_browser_assets(self):
        omitted = (
            "🖼️assets/👆️cursor/📐️cursors.3dm",
            "🖼️assets/🪧️logos/🧰️kit/☀️horizontal/📐️model.3dm",
            "🖼️assets/🪧️logos/🧰️kit/📐️model.3dm",
        )
        retained = ("🖼️assets/👆️cursor/pointer.svg", "assets/figure.glb")
        for path in (*omitted, *retained):
            source = self.site / path
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_bytes(b"fixture")
        result = self.publish()
        self.assertEqual(result.returncode, 0, result.stderr)
        for path in omitted:
            self.assertFalse((self.target / path).exists(), path)
        for path in retained:
            self.assertEqual((self.target / path).read_bytes(), b"fixture", path)

    def test_authored_description_is_preserved(self):
        build_page = self.site / "index.html"
        initial = build_page.read_text(encoding="utf-8")
        description = '<meta name="Description" content="Author description">'
        build_page.write_text(initial.replace("</head>", f"{description}</head>"), encoding="utf-8")
        result = self.publish()
        self.assertEqual(result.returncode, 0, result.stderr)
        published = (self.target / "index.html").read_text(encoding="utf-8")
        self.assertIn(description, published)
        self.assertEqual(published.casefold().count('name="description"'), 1)

    def test_duplicate_description_refuses_before_writing(self):
        build_page = self.site / "index.html"
        initial = build_page.read_text(encoding="utf-8")
        description = '<meta name="description" content="Duplicate">'
        build_page.write_text(initial.replace("</head>", f"{description}{description}</head>"), encoding="utf-8")
        result = self.publish()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("invalid metadata", result.stderr)
        self.assertFalse((self.target / "assets").exists())


if __name__ == "__main__":
    unittest.main()
