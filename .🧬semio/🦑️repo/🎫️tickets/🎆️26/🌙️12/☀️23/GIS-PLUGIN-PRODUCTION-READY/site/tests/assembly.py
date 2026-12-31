"""🧪 Exercises the Pages assembler against temporary checkouts."""
from pathlib import Path
import runpy
import os
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch

SITE = Path(__file__).resolve().parents[1]


class AssemblyTests(unittest.TestCase):
    def setUp(self):
        generated = SITE.parent / "🗑️generated" / "site"
        generated.mkdir(exist_ok=True)
        directory = tempfile.TemporaryDirectory(dir=generated)
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        self.map, self.terrain, self.pages = (root / name for name in ("map", "terrain", "pages"))
        for bundle in (self.map, self.terrain):
            bundle.mkdir()
            (bundle / "index.html").write_text("<html><title>Fixture</title><body></body></html>")
        self.pages.mkdir()
        (self.pages / "index.html").write_text("Published")
        (self.pages / "custom.txt").write_text("Keep this")
        (self.pages / ".git").mkdir()

    def assemble(self, target=None):
        with patch.object(sys, "argv", ["assemble.py", str(self.map), str(self.terrain), str(target or self.pages)]):
            runpy.run_path(str(SITE / "assemble.py"), run_name="__main__")

    def test_conflicting_bundles_preserve_previous_release(self):
        (self.map / "shared.js").write_text("map")
        (self.terrain / "shared.js").write_text("terrain")
        with self.assertRaises(SystemExit) as failure:
            self.assemble()
        self.assertNotEqual(failure.exception.code, 0)
        self.assertEqual((self.pages / "index.html").read_text(), "Published")
        self.assertFalse((self.pages / "shared.js").exists())

    def test_differently_cased_directory_routes_refuse_publication(self):
        for bundle, directory, entry in [(self.map, "base", "map.js"), (self.terrain, "Base", "terrain.js")]:
            folder = bundle / directory
            folder.mkdir()
            (folder / entry).write_text(entry)
        with self.assertRaises(SystemExit) as failure:
            self.assemble()
        self.assertIn("case or normalization", str(failure.exception))
        self.assertEqual((self.pages / "index.html").read_text(), "Published")

    def test_windows_reserved_names_are_refused(self):
        check = runpy.run_path(str(SITE / "assemble.py"))["check_portable_path"]
        for name in ("aux.csv", "trailing.", "stream:tile", "logo?.svg"):
            with self.subTest(name=name), self.assertRaisesRegex(SystemExit, "Reserved Windows publication path"):
                check(Path("assets") / name, self.pages, {})

    def test_destination_path_length_refuses_publication(self):
        destination = self.pages / ("d" * 50) / ("e" * 60) / ("f" * 70)
        with self.assertRaises(SystemExit) as failure:
            self.assemble(destination)
        self.assertIn("256 UTF-16 code units", str(failure.exception))
        self.assertFalse(destination.exists())

    def test_keeps_private_build_markers_out_of_published_content(self):
        for bundle, owner in ((self.map, "map"), (self.terrain, "terrain")):
            (bundle / ".semio-artifact.json").write_text(owner)
        plugin = self.map / "module"
        plugin.mkdir()
        (plugin / "🧾️receipt.json").write_text("runtime")
        self.assemble()
        self.assertFalse((self.pages / ".semio-artifact.json").exists())
        self.assertEqual((self.pages / "module/🧾️receipt.json").read_text(), "runtime")

    def test_excludes_native_sources_from_the_browser_inventory(self):
        (self.map / "icons.cs").write_text("generated native source")
        (self.map / "icons.svg").write_text("<svg/>")
        self.assemble()
        self.assertFalse((self.pages / "icons.cs").exists())
        self.assertNotIn("/icons.cs", (self.pages / "offline.js").read_text())
        self.assertTrue((self.pages / "icons.svg").is_file())

    def test_publish_preserves_checkout_and_removes_managed_stale_files(self):
        (self.map / "old.js").write_text("old")
        self.assemble()
        self.assertTrue((self.pages / "old.js").is_file())
        (self.map / "old.js").unlink()
        (self.map / "new.js").write_text("new")
        self.assemble()
        self.assertFalse((self.pages / "old.js").exists())
        self.assertEqual((self.pages / "new.js").read_text(), "new")
        self.assertEqual((self.pages / "custom.txt").read_text(), "Keep this")
        self.assertTrue((self.pages / ".git").is_dir())
        self.assertIn("semio · Map", (self.pages / "map/index.html").read_text(encoding="utf-8"))

    def test_publish_failure_rolls_back_changed_and_created_files(self):
        (self.map / "a.js").write_text("new")
        (self.pages / "a.js").write_text("old")
        os.chmod(self.pages / "a.js", 0o640)
        os.utime(self.pages / "a.js", ns=(1600000000000000000, 1600000000000000000))
        before = (self.pages / "a.js").stat()
        (self.map / "b.js").write_text("created")
        original = Path.replace
        def fail_on_entry(source, target):
            if Path(target) == self.pages / "index.html":
                raise OSError("injected publication failure")
            return original(source, target)
        with patch.object(Path, "replace", fail_on_entry), self.assertRaises(OSError):
            self.assemble()
        self.assertEqual((self.pages / "a.js").read_text(), "old")
        after = (self.pages / "a.js").stat()
        self.assertEqual((after.st_mtime_ns, after.st_mode), (before.st_mtime_ns, before.st_mode))
        self.assertFalse((self.pages / "b.js").exists())
        self.assertEqual((self.pages / "index.html").read_text(), "Published")
        self.assertEqual((self.pages / "custom.txt").read_text(), "Keep this")
        self.assertTrue((self.pages / ".git").is_dir())

    def test_rollback_preserves_foreign_edit(self):
        (self.map / "a.js").write_text("new")
        (self.pages / "a.js").write_text("old")
        original = Path.replace
        def intervene(source, target):
            if Path(target) == self.pages / "index.html":
                (self.pages / "a.js").write_text("foreign")
                raise OSError("injected publication failure")
            return original(source, target)
        with patch.object(Path, "replace", intervene), self.assertRaises(ExceptionGroup) as failure:
            self.assemble()
        self.assertIn("rollback was incomplete", str(failure.exception))
        recovery = next(x for x in failure.exception.exceptions if isinstance(x, OSError) and str(x).startswith("Recovery backups: "))
        backup = Path(str(recovery).removeprefix("Recovery backups: "))
        self.addCleanup(shutil.rmtree, backup, ignore_errors=True)
        self.assertEqual((backup / "a.js").read_text(), "old")
        self.assertEqual((self.pages / "a.js").read_text(), "foreign")
        self.assertEqual((self.pages / "index.html").read_text(), "Published")

    def test_absent_target_is_rechecked_before_install(self):
        source = self.map / "a.js"
        source.write_text("new")
        original = shutil.copy2
        def intervene(source_path, target_path, *args, **kwargs):
            result = original(source_path, target_path, *args, **kwargs)
            if Path(source_path).name == "a.js" and Path(target_path).parent == self.pages:
                (self.pages / "a.js").write_text("foreign")
            return result
        with patch.object(shutil, "copy2", intervene), self.assertRaisesRegex(OSError, "Publication target changed"):
            self.assemble()
        self.assertEqual((self.pages / "a.js").read_text(), "foreign")
        self.assertEqual((self.pages / "index.html").read_text(), "Published")

    def test_stale_removal_failure_restores_prior_release(self):
        for name in ("a-old.js", "b-old.js"):
            (self.map / name).write_text(name)
        self.assemble()
        for name in ("a-old.js", "b-old.js"):
            (self.map / name).unlink()
        original = Path.unlink
        def fail_second(path, *args, **kwargs):
            if path == self.pages / "b-old.js":
                raise OSError("injected stale failure")
            return original(path, *args, **kwargs)
        with patch.object(Path, "unlink", fail_second), self.assertRaises(OSError):
            self.assemble()
        self.assertEqual((self.pages / "a-old.js").read_text(), "a-old.js")
        self.assertEqual((self.pages / "b-old.js").read_text(), "b-old.js")
        self.assertIn("/a-old.js", (self.pages / "offline.js").read_text())

    def test_editors_have_bilingual_navigation_when_scripts_are_disabled(self):
        self.assemble()
        for route in ("map", "terrain"):
            html = (self.pages / route / "index.html").read_text(encoding="utf-8")
            self.assertIn('<noscript>', html)
            fallback = html.split('<noscript>', 1)[1].split('</noscript>', 1)[0]
            self.assertIn('visibility:visible', fallback)
            self.assertIn('<p lang="en">', fallback)
            self.assertIn('<p lang="de">', fallback)
            self.assertIn('<a href="/">semio GIS</a>', fallback)

    def test_nested_entry_points_use_the_shared_favicon(self):
        (self.map / "favicon.svg").write_text("<svg/>")
        (self.map / "index.html").write_text(
            '<html><title>Fixture</title><link rel="icon" href="./favicon.svg"><body></body></html>'
        )
        self.assemble()
        self.assertIn('href="/favicon.svg"', (self.pages / "map/index.html").read_text(encoding="utf-8"))

    def test_missing_asset_preserves_previous_release(self):
        (self.map / "index.html").write_text(
            '<html><title>Fixture</title><body><script src="/absent.js"></script></body></html>'
        )
        with self.assertRaises(SystemExit) as failure:
            self.assemble()
        self.assertNotEqual(failure.exception.code, 0)
        self.assertEqual((self.pages / "index.html").read_text(), "Published")

    def test_bundle_cannot_be_its_own_destination(self):
        with self.assertRaises(SystemExit) as failure:
            self.assemble(self.map)
        self.assertNotEqual(failure.exception.code, 0)
        self.assertTrue((self.map / "index.html").is_file())


if __name__ == "__main__":
    unittest.main()
