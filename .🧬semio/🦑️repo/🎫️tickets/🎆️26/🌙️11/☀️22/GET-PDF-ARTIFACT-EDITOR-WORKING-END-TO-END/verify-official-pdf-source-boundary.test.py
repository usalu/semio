import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

HERE = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("boundary", HERE / "verify-official-pdf-source-boundary.py")
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)
CASES = json.loads((HERE / "official-pdf-source-boundary-cases.json").read_bytes())


def encoded(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def digest(data):
    return hashlib.sha256(data).hexdigest()


class Boundary(unittest.TestCase):
    def setUp(self):
        generated = HERE / "🗑️generated"
        generated.mkdir(exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=generated)
        root = Path(self.temp.name)
        self.stage = root / "stage"
        tree = self.stage / "tree"
        names = ["x/✏️editor/📜️source/⚙️producer.rs", "x/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs"]
        for name in names:
            file = tree / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(CASES["sha256"]["utf8"].encode())
        self.rows = [[name, CASES["sha256"]["hex"]] for name in names]
        self.cut = "a" * 64
        modules = root / "c" / self.cut / "browser" / "prototype" / "modules"
        self.module = modules / "📘️stdio-pdf"
        self.module.mkdir(parents=True)
        self.completion = modules / ".c" / self.module.name / "completion.json"
        self.browser = modules / ".r" / self.module.name / "receipt.json"
        self.completion.parent.mkdir(parents=True)
        self.browser.parent.mkdir(parents=True)
        self.manifest = {"schema":"semio.plugin.component-sources/v1", "rows":self.rows, "sourceTreeDigest":B.source_digest(self.rows)}
        self.receipt = {"schema":"semio.plugin.component-receipt/v1", "pluginId":"stdio-pdf", "packageId":"semio:stdio-pdf", "target":"wasm32-wasip2", "profile":"prototype", "sourceTreeDigest":self.manifest["sourceTreeDigest"], "wasmSha256":"b" * 64}
        self.write_group()

    def tearDown(self):
        self.temp.cleanup()

    def write_group(self):
        base = B.EDITOR_BASE
        receipt = encoded(self.receipt)
        sources = encoded(self.manifest)
        transpile = encoded({"version":1,"profile":"prototype","componentReceiptSha256":digest(receipt),"rawComponentSha256":self.receipt["wasmSha256"],"transpile":{"key":{"tools":{"base":base}}}})
        files = []
        for name, data in [(base+".component.json",receipt),(base+".sources.json",sources),(base+".transpile.json",transpile)]:
            (self.module / name).write_bytes(data)
            files.append({"path":name,"bytes":len(data),"sha256":digest(data)})
        browser = encoded({"version":1,"identity":{"owner":B.OWNER_CRATE+"/Cargo.toml:browser","plugin":"stdio-pdf","package":"semio-hub-stdio-pdf-component","profile":"prototype","sourceCutDigest":self.cut},"files":files})
        self.browser.write_bytes(browser)
        self.completion.write_bytes(encoded({"version":1,"sourceCutDigest":self.cut,"plugin":"stdio-pdf","profile":"prototype","browserReceiptSha256":digest(browser),"members":[{"component":B.EDITOR_COMPONENT,"package":B.EDITOR_PACKAGE,"cratePath":B.EDITOR_CRATE,"componentReceiptSha256":digest(receipt),"transpileReceiptSha256":digest(transpile)}]}))

    def test_group_and_monolith(self):
        self.assertEqual(digest(CASES["sha256"]["utf8"].encode()), CASES["sha256"]["hex"])
        self.assertEqual(B.verify(self.stage, self.module)["matched"], CASES["expectedNativePaths"])
        self.completion.unlink()
        (self.module / (B.EDITOR_BASE+".component.json")).unlink()
        (self.module / "🧾️receipt.json").write_bytes(encoded(self.receipt))
        (self.module / "🧾️sources.json").write_bytes(encoded(self.manifest))
        self.assertEqual(B.verify(self.stage, self.module)["matched"], 2)

    def test_declaration_carve_inputs(self):
        tree = self.stage / "tree"
        declaration = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🧾️artifact-declaration/📦️packages/🦀️rust"
        editor = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors"
        names = [declaration + "/Cargo.toml", declaration + "/🦀️.rs"] + [editor + suffix + "/📦️packages/🦀️rust/Cargo.toml" for suffix in ("", "/🗂️base-a-e-h", "/🗂️ua-vt-x")]
        for name in names:
            path = tree / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"abc")
        self.rows.extend([[name, digest(b"abc")] for name in names])
        self.manifest["sourceTreeDigest"] = B.source_digest(self.rows)
        self.receipt["sourceTreeDigest"] = self.manifest["sourceTreeDigest"]
        self.write_group()
        self.assertEqual(B.verify(self.stage, self.module)["matched"], 7)
        for name in names:
            with self.subTest(name=name):
                path = tree / name
                path.write_bytes(b"changed")
                self.assertIn(name, B.verify(self.stage, self.module)["different"])
                path.write_bytes(b"abc")
        (tree / names[0]).unlink()
        with self.assertRaises(ValueError):
            B.verify(self.stage, self.module)

    def test_invalid_group_cannot_downgrade(self):
        (self.module / "🧾️receipt.json").write_bytes(encoded(self.receipt))
        (self.module / "🧾️sources.json").write_bytes(encoded(self.manifest))
        self.completion.unlink()
        with self.assertRaises(FileNotFoundError):
            B.verify(self.stage, self.module)

    def test_tampering(self):
        for path, mutate in [(self.completion, lambda x: x.update(sourceCutDigest="c"*64)), (self.completion, lambda x: x["members"][0].update(package="other")), (self.browser, lambda x: x["files"][0].update(sha256="0"*64)), (self.module / (B.EDITOR_BASE+".sources.json"), lambda x: x["rows"][0].__setitem__(1,"0"*64)), (self.module / (B.EDITOR_BASE+".transpile.json"), lambda x: x.update(rawComponentSha256="0"*64))]:
            with self.subTest(path=path):
                self.write_group()
                value = json.loads(path.read_bytes())
                mutate(value)
                path.write_bytes(encoded(value))
                with self.assertRaises(ValueError):
                    B.verify(self.stage, self.module)
        self.write_group()
        (self.stage / "tree" / self.rows[0][0]).write_bytes(b"changed")
        self.assertEqual(len(B.verify(self.stage, self.module)["different"]), 1)


if __name__ == "__main__":
    unittest.main()
