import importlib.util
import json
import shutil
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).parent
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("sync_play", HERE / "sync-play.py")
sync = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(sync)
ROOT = HERE / "🗑️generated" / "sync-play-fixture"


def encoded(value):
    return json.dumps(value, ensure_ascii=False).encode()


class SyncTest(unittest.TestCase):
    def setUp(self):
        shutil.rmtree(ROOT, ignore_errors=True)
        self.export = ROOT / "export"
        self.family = self.export / "play"
        self.destination = ROOT / "checkout"
        self.family.mkdir(parents=True)
        (self.destination / ".git").mkdir(parents=True)
        self.tracked = {"index.html", "old.js", "CNAME", ".nojekyll", ".nx-artifact.json"}
        self.files = {"index.html": b'<html><script src="./assets/app.js"></script></html>', "assets/app.js": b'console.log(1)', "CNAME": b'play.semio-tech.com\n', ".nojekyll": b''}
        for path, data in self.files.items():
            target = self.family / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        self.seal()
        for path, data in {"index.html": b'old', "old.js": b'old', "CNAME": self.files["CNAME"], ".nojekyll": b'', "unknown.txt": b'keep', ".git/keep": b'keep'}.items():
            (self.destination / path).write_bytes(data)
        (self.destination / ".nx-artifact.json").write_bytes(encoded({"owner": "play:site", "files": ["index.html", "old.js", "CNAME", ".nojekyll"]}))
        self.dirty = False
        self.patch = patch.object(sync, "git", self.git)
        self.patch.start()
        self.addCleanup(self.patch.stop)

    def seal(self):
        rows = [{"path": path, "bytes": len(data), "sha256": sync.digest(data)} for path, data in self.files.items()]
        witness = encoded({"version": 1, "mode": "release", "family": "play", "files": rows})
        (self.family / sync.WITNESS).write_bytes(witness)
        cohort = encoded({"version": 1, "mode": "release", "pages": [{"family": "play", "manifestSha256": sync.digest(witness)}]})
        (self.export / sync.COHORT).write_bytes(cohort)
        (self.export / sync.DESCRIPTOR).write_bytes(encoded({"version": 1, "mode": "release", "cohortSha256": sync.digest(cohort), "families": [{"family": "play", "host": "play.semio-tech.com", "directory": "play"}]}))

    def git(self, destination, *args):
        if args[0] == "status":
            return b' M index.html\0' if self.dirty else b''
        return b''.join(path.encode() + b'\0' for path in self.tracked)

    def test_dry_run_and_apply_preserve_unknown_and_metadata(self):
        sync.synchronize(self.export, self.destination)
        self.assertEqual((self.destination / "index.html").read_bytes(), b'old')
        sync.synchronize(self.export, self.destination, True)
        self.assertFalse((self.destination / "old.js").exists())
        self.assertFalse((self.destination / ".nx-artifact.json").exists())
        self.assertEqual((self.destination / "unknown.txt").read_bytes(), b'keep')
        self.assertEqual((self.destination / ".git/keep").read_bytes(), b'keep')
        for path, data in self.files.items():
            self.assertEqual((self.destination / path).read_bytes(), data)
        self.assertEqual((self.destination / sync.WITNESS).read_bytes(), (self.family / sync.WITNESS).read_bytes())

    def test_dirty_and_untracked_collision_refused(self):
        self.dirty = True
        with self.assertRaisesRegex(ValueError, "tracked changes"):
            sync.synchronize(self.export, self.destination, True)
        self.dirty = False
        (self.destination / "assets").mkdir()
        (self.destination / "assets/app.js").write_bytes(b'unknown')
        with self.assertRaisesRegex(ValueError, "collision"):
            sync.synchronize(self.export, self.destination, True)
        self.assertEqual((self.destination / "index.html").read_bytes(), b'old')

    def test_invalid_witness_file_and_missing_reference_refused(self):
        (self.family / "assets/app.js").write_bytes(b'tampered')
        with self.assertRaisesRegex(ValueError, "Digest"):
            sync.plan(self.export, self.destination)
        (self.family / "assets/app.js").write_bytes(self.files["assets/app.js"])
        self.files["index.html"] = b'<script src="./missing.js"></script>'
        (self.family / "index.html").write_bytes(self.files["index.html"])
        self.seal()
        with self.assertRaisesRegex(ValueError, "Missing local HTML asset"):
            sync.plan(self.export, self.destination)
        (self.export / sync.COHORT).write_bytes(b'broken')
        with self.assertRaisesRegex(ValueError, "cohort digest"):
            sync.plan(self.export, self.destination)

    def test_equivalent_cname_matches_release_witness(self):
        cname = self.destination / "CNAME"
        cname.write_bytes(b'PLAY.SEMIO-TECH.COM\r\n')
        sync.synchronize(self.export, self.destination, True)
        self.assertEqual(cname.read_bytes(), self.files["CNAME"])

    def test_changed_metadata_refused(self):
        (self.destination / "CNAME").write_bytes(b'other.example\n')
        with self.assertRaisesRegex(ValueError, "Hosting metadata differs"):
            sync.plan(self.export, self.destination)


if __name__ == "__main__":
    try:
        unittest.main()
    finally:
        shutil.rmtree(ROOT, ignore_errors=True)
