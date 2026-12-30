import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("frozen", Path(__file__).with_name("frozen-tree.py"))
frozen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(frozen)

class FrozenTree(unittest.TestCase):
    def test_prepare_and_reject_drift(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent.parent / "🗑️generated") as tmp:
            base = Path(tmp); source = base / "cut"; tree = base / "tree"; source.mkdir()
            relative = "🧰️framework/🔨️modules/example.ts"
            file = source / relative; file.parent.mkdir(parents=True); file.write_text("export const x = 1;\n")
            digest = hashlib.sha256(file.read_bytes()).hexdigest()
            (source / ".snapshot.rows").write_text(f"f\t{relative}\t{digest}\t-\n")
            source_digest = hashlib.sha256((source / ".snapshot.rows").read_bytes()).hexdigest()
            (source / ".snapshot.json").write_text(json.dumps({"digest": source_digest}))
            rows = frozen.roster(source); expected = frozen.aggregate(rows)
            seal = frozen.attest(source, source_digest, len(rows), expected)
            frozen.prepare(source, tree, seal)
            self.assertEqual(frozen.roster(tree), rows)
            extra = tree / "🧰️framework/🔨️modules/extra.json"
            extra.write_text("{}")
            with self.assertRaises(ValueError): frozen.verify(tree, seal)
            extra.unlink()
            try:
                extra.symlink_to(file)
            except OSError:
                pass
            else:
                with self.assertRaises(ValueError): frozen.verify(tree, seal)
                extra.unlink()
            (tree / relative).write_text("changed")
            with self.assertRaises(ValueError): frozen.verify(tree, seal)
            with self.assertRaises(ValueError): frozen.attest(source, "b" * 64, len(rows), expected)
            with self.assertRaises(ValueError): frozen.prepare(source, source / "nested", seal)
            with self.assertRaises(ValueError): frozen.prepare(source, tree, seal)
            file.write_text("source changed")
            with self.assertRaises(ValueError): frozen.prepare(source, base / "other", seal)

if __name__ == "__main__": unittest.main()
