"""🧪️ Verify the overlay against retained and synthetic in-memory states."""
import runpy
import sys
import unittest
from pathlib import Path

ticket = Path(__file__).parent
overlay = runpy.run_path(str(ticket / "🐍️typed-size-refusal-overlay.py"))
live = Path(sys.argv.pop(1)).resolve()
pinned = Path(sys.argv.pop(1)).resolve()
data = {}
for path in set(overlay["BASELINES"]) | set(overlay["KEPT"]):
    item = pinned / path
    if item.exists():
        data[("pinned", path)] = item.read_bytes()
for path in overlay["LIVE"]:
    data[("live", path)] = (live / path).read_bytes()


class MemoryFile:
    def __init__(self, tree, path):
        self.tree, self.path = tree, path

    def exists(self):
        return (self.tree, self.path) in data

    def read_bytes(self):
        return data[(self.tree, self.path)]


class MemoryRoot:
    def __init__(self, tree):
        self.tree = tree

    def __truediv__(self, path):
        return MemoryFile(self.tree, path)


class OverlayTest(unittest.TestCase):
    def setUp(self):
        self.original = data.copy()

    def tearDown(self):
        data.clear()
        data.update(self.original)

    def test_retained_and_idempotent(self):
        changes = overlay["prepare"](MemoryRoot("live"), MemoryRoot("pinned"))
        self.assertEqual(set(changes), set(overlay["BASELINES"]))
        for path, content in changes.items():
            self.assertEqual(overlay["digest"](content), overlay["REVISED"][path])
            data[("pinned", path)] = content
        self.assertEqual(overlay["prepare"](MemoryRoot("live"), MemoryRoot("pinned")), {})

    def test_rejects_foreign_or_partial_source_before_any_write(self):
        for tree, path in [("pinned", overlay["OPEN"]), ("pinned", next(iter(overlay["KEPT"]))), ("live", overlay["OWNER"])]:
            previous = data[(tree, path)]
            data[(tree, path)] = previous + b"\nforeign\n"
            before = data.copy()
            with self.assertRaises(ValueError):
                overlay["prepare"](MemoryRoot("live"), MemoryRoot("pinned"))
            self.assertEqual(before, data)
            data[(tree, path)] = previous

    def test_transforms_only_the_intended_pinned_blocks(self):
        changes = overlay["prepare"](MemoryRoot("live"), MemoryRoot("pinned"))
        read = changes[overlay["CHANNEL"]].decode()
        open_document = changes[overlay["OPEN"]].decode()
        self.assertIn("new DocumentArchiveFaultError(", read)
        self.assertIn("const advanced = (answer.status?.completed ?? completed) > completed;", read)
        self.assertIn("await nextArchivePollTurnV1(advanced);", read)
        poll = changes[overlay["POLL_HOST"]].decode()
        self.assertIn("hostContinuations.yieldContinuation() : unthrottledPause(32)", poll)
        self.assertIn("acceptArchiveSizeRefusalV1(error, entry", open_document)
        self.assertIn("target?.loadedArchive", open_document)
        self.assertEqual(changes[overlay["OWNER"]], data[("live", overlay["OWNER"])])


if __name__ == "__main__":
    unittest.main()
