"""🧪 Exercises the Pages assembler against temporary checkouts."""
from pathlib import Path
import runpy
import hashlib
import json
import os
import shutil
import signal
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

    def test_retains_immutable_assets_for_one_prior_release(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        root = self.pages.parent
        releases = [root / name for name in ("previous", "next", "future")]
        for release in releases:
            (release / "assets").mkdir(parents=True)
        old, next_release, future = releases
        old_asset = Path("assets/chunk-abcd1234.js")
        new_asset = Path("assets/chunk-efgh5678.js")
        mutable = Path("assets/runtime.js")
        (old / old_asset).write_bytes(b"old lazy module")
        (old / mutable).write_bytes(b"old mutable asset")
        (next_release / new_asset).write_bytes(b"new lazy module")
        for release, paths in ((old, [old_asset, mutable]), (next_release, [new_asset]), (future, [])):
            manifest = json.dumps(["/" + path.as_posix() for path in paths])
            (release / "offline.js").write_text(f"const FILES = new Set({manifest});\n")
        module["publish"](old, self.pages)
        module["retain_previous_assets"](old, next_release)
        self.assertEqual((next_release / old_asset).read_bytes(), b"old lazy module")
        self.assertFalse((next_release / mutable).exists())
        module["publish"](next_release, self.pages)
        self.assertEqual((self.pages / old_asset).read_bytes(), b"old lazy module")
        self.assertFalse((self.pages / mutable).exists())
        module["retain_previous_assets"](next_release, future)
        self.assertEqual((future / new_asset).read_bytes(), b"new lazy module")
        self.assertFalse((future / old_asset).exists())
        module["publish"](future, self.pages)
        self.assertTrue((self.pages / new_asset).is_file())
        self.assertFalse((self.pages / old_asset).exists())
        self.assertEqual((self.pages / "custom.txt").read_text(), "Keep this")

    def test_previous_assets_cannot_mask_missing_or_changed_current_files(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        root = self.pages.parent
        old, staged = root / "previous", root / "next"
        path = Path("assets/chunk-abcd1234.js")
        for release in (old, staged):
            (release / "assets").mkdir(parents=True)
            manifest = json.dumps(["/" + path.as_posix()])
            (release / "offline.js").write_text(f"const FILES = new Set({manifest});\n")
        (old / path).write_bytes(b"old lazy module")
        with self.assertRaisesRegex(SystemExit, "missing from the new release"):
            module["retain_previous_assets"](old, staged)
        self.assertFalse((staged / path).exists())
        (staged / path).write_bytes(b"changed content with the same path")
        with self.assertRaisesRegex(SystemExit, "bytes disagree"):
            module["retain_previous_assets"](old, staged)
        self.assertEqual((staged / path).read_bytes(), b"changed content with the same path")

    def test_retention_rejects_an_older_release_replaced_during_copy(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        old, staged = self.pages.parent / "previous", self.pages.parent / "next"
        first, later = Path("assets/chunk-abcd1234.js"), Path("assets/chunk-efgh5678.js")
        for release in (old, staged):
            (release / "assets").mkdir(parents=True)
            files = ["/" + path.as_posix() for path in (first, later)] if release == old else []
            (release / "offline.js").write_text(f"const FILES = new Set({json.dumps(files)});\n")
        (old / first).write_bytes(b"first lazy module")
        (old / later).write_bytes(b"second lazy module")
        copy = shutil.copyfile

        def replace_previous_asset(source, destination, *args, **kwargs):
            result = copy(source, destination, *args, **kwargs)
            if Path(source) == old / first:
                (old / later).write_bytes(b"changed lazy module")
            return result

        with patch.object(shutil, "copyfile", replace_previous_asset):
            with self.assertRaisesRegex(OSError, "Previous release changed"):
                module["retain_previous_assets"](old, staged)
        self.assertFalse((staged / first).exists())
        self.assertFalse((staged / later).exists())
        self.assertFalse((staged / module["PREVIOUS_ASSETS"]).exists())

    def test_receipt_rejects_different_copied_bytes_before_publication(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        asset = self.map / "asset.js"
        asset.write_bytes(b"publisher bytes")
        receipts = {
            bundle: {path.name: (len(data), hashlib.sha256(data).hexdigest())
                     for path in bundle.iterdir() if (data := path.read_bytes())}
            for bundle in (self.map, self.terrain)
        }
        copy = shutil.copyfile

        def change_copied_bytes(source, destination, *args, **kwargs):
            result = copy(source, destination, *args, **kwargs)
            if Path(source) == asset:
                Path(destination).write_bytes(b"unexpected copy")
            return result

        with patch.object(shutil, "copyfile", change_copied_bytes):
            with self.assertRaisesRegex(OSError, "browser publication receipt"):
                module["main"]([str(self.map), str(self.terrain), str(self.pages)], browser_receipts=receipts)
        self.assertEqual((self.pages / "index.html").read_text(), "Published")
        self.assertFalse((self.pages / asset.name).exists())

    def test_bundle_change_during_copy_does_not_publish_a_mixed_release(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        first = self.map / "asset-a.js"
        later = self.terrain / "asset-z.js"
        first.write_bytes(b"first")
        later.write_bytes(b"original")
        copy = shutil.copyfile

        def replace_bundle_file(source, destination, *args, **kwargs):
            result = copy(source, destination, *args, **kwargs)
            if Path(source) == first:
                later.write_bytes(b"newly built")
            return result

        with patch.object(shutil, "copyfile", replace_bundle_file):
            with self.assertRaisesRegex(OSError, "Bundle changed"):
                module["main"]([str(self.map), str(self.terrain), str(self.pages)])
        self.assertEqual((self.pages / "index.html").read_text(), "Published")
        self.assertFalse((self.pages / later.name).exists())

    def test_bundle_cannot_replace_the_previous_asset_custody_record(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        (self.map / module["PREVIOUS_ASSETS"]).write_text("[]")
        with self.assertRaisesRegex(SystemExit, "reserved release path"):
            module["main"]([str(self.map), str(self.terrain), str(self.pages)])
        self.assertEqual((self.pages / "index.html").read_text(), "Published")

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

    def test_interruption_restores_managed_checkout_after_a_file_was_replaced(self):
        module = runpy.run_path(str(SITE / "assemble.py"))
        staged = self.pages.parent / "candidate"
        staged.mkdir()
        (staged / "index.html").write_text("New landing")
        (staged / "new.js").write_text("New asset")
        original = (self.pages / "index.html").read_bytes()
        replace = Path.replace
        interrupted = False

        def interrupt_after_replace(source, target):
            nonlocal interrupted
            result = replace(source, target)
            if Path(target) == self.pages / "index.html" and not interrupted:
                interrupted = True
                signal.raise_signal(signal.SIGINT)
            return result

        try:
            with patch.object(Path, "replace", interrupt_after_replace):
                with self.assertRaisesRegex(InterruptedError, "Publication cancelled"):
                    module["publish"](staged, self.pages)
        except KeyboardInterrupt:
            self.fail("An interrupt escaped the publication rollback")
        self.assertTrue(interrupted)
        self.assertEqual((self.pages / "index.html").read_bytes(), original)
        self.assertFalse((self.pages / "new.js").exists())


if __name__ == "__main__":
    unittest.main()
