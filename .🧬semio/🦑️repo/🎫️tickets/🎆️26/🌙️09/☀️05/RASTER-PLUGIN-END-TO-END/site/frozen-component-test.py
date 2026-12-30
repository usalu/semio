import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("component", Path(__file__).with_name("frozen-component.py"))
component = importlib.util.module_from_spec(spec)
spec.loader.exec_module(component)

class FrozenComponent(unittest.TestCase):
    def test_candidate_custody_and_atomic_copy(self):
        law = json.loads(Path(__file__).with_name("frozen-artifact-law.json").read_text())
        self.assertEqual({row["id"] for row in law["cases"]}, {"exact-component", "missing-receipt", "wrong-raw-component", "changed-module-file", "wrong-source-rows", "unsupported-engine", "already-attached"})
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent.parent / "🗑️generated") as tmp:
            base = Path(tmp); snapshot = base / "snapshot"; source = base / "source"; tree = base / "tree"
            snapshot.mkdir(); source.mkdir(); tree.mkdir()
            digest = lambda data: hashlib.sha256(data).hexdigest()
            text = b"source"; text_digest = digest(text)
            (snapshot / ".snapshot.rows").write_text(f"f\tinput.rs\t{text_digest}\t-\n")
            snapshot_digest = component.sha(snapshot / ".snapshot.rows")
            (snapshot / ".snapshot.json").write_text(json.dumps({"digest": snapshot_digest}))
            rows = [["input.rs", text_digest]]
            source_digest = digest(json.dumps(rows, separators=(",", ":")).encode())
            raw = base / "component.wasm"; raw.write_bytes(b"01234567")
            receipt = {"schema":"semio.plugin.component-receipt/v1", "pluginId":"raster", "packageId":"semio:raster", "profile":"release", "target":"wasm32-wasip2", "wasmSha256":component.sha(raw), "wasmBytes":8, "semanticDescriptorSha256":"a"*64, "toolchain":"rustc test (abcdef)", "sourceTreeDigest":source_digest, "provenanceSha256":"b"*64}
            (source / component.RECEIPT).write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
            (source / component.SOURCES).write_text(json.dumps({"schema":"semio.plugin.component-sources/v1", "sourceTreeDigest":source_digest, "rows":rows}))
            (source / "entry.js").write_text("hello")
            transpile = {"version":1, "profile":"release", "componentReceiptSha256":component.sha(source / component.RECEIPT), "rawComponentSha256":component.sha(raw), "optimized":[], "transpile":{"files":[{"path":"entry.js", "sha256":component.sha(source / "entry.js"), "bytes":5}]}}
            (source / component.TRANSPILE).write_text(json.dumps(transpile))
            names = [component.RECEIPT, component.SOURCES, component.TRANSPILE, "entry.js"]
            (source / component.OWNER).write_text(json.dumps({"version":1, "owner":"🌎️hub/🧩️compositions/🖨️raster/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser", "files":names}))
            roster = {"version":1, "kind":"raster-component", "files":{name:component.sha(source / name) for name in names + [component.OWNER]}}
            roster_file = base / "roster.json"; roster_file.write_text(json.dumps(roster))
            def validate(): return component.validate(snapshot, source, raw, roster_file, component.sha(roster_file), snapshot_digest)
            admitted = validate(); component.attach(tree, source, admitted)
            self.assertEqual((tree / component.DESTINATION / "entry.js").read_text(), "hello")
            with self.assertRaises(ValueError): component.attach(tree, source, admitted)
            (source / "entry.js").write_text("other")
            with self.assertRaises(ValueError): validate()
            second = base / "second"; second.mkdir()
            with self.assertRaises(ValueError): component.attach(second, source, admitted)
            self.assertFalse((second / component.DESTINATION).exists())
            self.assertFalse((second / (component.DESTINATION + ".lock")).exists())
            (source / "entry.js").write_text("hello")
            raw.write_bytes(b"xxxxxxxx")
            with self.assertRaises(ValueError): validate()
            raw.write_bytes(b"01234567")
            receipt_path = source / component.RECEIPT
            receipt_bytes = receipt_path.read_bytes(); receipt_path.unlink()
            with self.assertRaises(OSError): validate()
            receipt_path.write_bytes(receipt_bytes)
            snapshot_rows = snapshot / ".snapshot.rows"
            snapshot_rows.write_text("f\tinput.rs\t" + "0" * 64 + "\t-\n")
            with self.assertRaises(ValueError): validate()
            snapshot_rows.write_text(f"f\tinput.rs\t{text_digest}\t-\n")
            roster["kind"] = "engine"; roster_file.write_text(json.dumps(roster))
            with self.assertRaises(ValueError): validate()

if __name__ == "__main__": unittest.main()
