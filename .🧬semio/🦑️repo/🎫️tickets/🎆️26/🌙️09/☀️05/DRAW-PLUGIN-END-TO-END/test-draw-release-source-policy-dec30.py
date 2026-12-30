"""🧪 Exercise Draw release provenance against the current required inputs."""
from importlib.util import module_from_spec, spec_from_file_location
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

TICKET = Path(__file__).resolve().parent
WORKSPACE = Path.cwd()
POLICY = json.loads((TICKET / "draw-release-required-sources.json").read_bytes())
SPEC = spec_from_file_location("draw_pages_inventory", TICKET / "verify-pages-inventory-dec28.py")
inventory = module_from_spec(SPEC)
SPEC.loader.exec_module(inventory)


def fingerprint(root, path):
    raw = (root / path).read_bytes()
    return {"path": path, "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def roster(rows):
    encoded = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()
    return {"rows": rows, "sourceTreeDigest": hashlib.sha256(encoded).hexdigest()}


class ReleaseSourcePolicy(unittest.TestCase):
    def test_native_authority_rejects_an_omitted_or_stale_picture_module(self):
        required = tuple(POLICY["native"])
        rows = [[path, fingerprint(WORKSPACE, path)["sha256"]] for path in required]
        picture = next(path for path in required if path.endswith("🖼️picture/🦀️.rs"))
        self.assertEqual(inventory.verify_draw_sources(roster(rows), WORKSPACE, required)["checked"], len(required))
        with self.assertRaisesRegex(ValueError, "Required source is absent") as missing:
            inventory.verify_draw_sources(roster([row for row in rows if row[0] != picture]), WORKSPACE, required)
        self.assertIn(picture, str(missing.exception))
        stale = [[path, "0" * 64 if path == picture else digest] for path, digest in rows]
        with self.assertRaisesRegex(ValueError, "does not match the current workspace") as mismatch:
            inventory.verify_draw_sources(roster(stale), WORKSPACE, required)
        self.assertIn(picture, str(mismatch.exception))

    def test_vite_authority_rejects_an_omitted_or_stale_keyboard_module(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        required = tuple(POLICY["vite"])
        inputs = [fingerprint(WORKSPACE, path) for path in sorted(required, key=str.encode)]
        keyboard = next(path for path in required if path.endswith("🎯️keyboard-cursor/🟦️.tsx"))
        with TemporaryDirectory(dir=generated) as scratch:
            dist = Path(scratch)
            entry = "assets/draw-fixture.js"
            entry_path = dist / entry
            entry_path.parent.mkdir()
            entry_path.write_bytes(b"export const draw = true;")
            output = fingerprint(dist, entry)
            published = {entry: {**output, "start": True}}
            (dist / ".semio-artifact.json").write_text(json.dumps({"files": [entry, ".semio-vite-sources.json"]}))

            def verify(rows):
                record = {"version": 2, "owner": "os-dev:draw:react", "inputs": rows, "outputs": [output], "startup": [entry]}
                (dist / ".semio-vite-sources.json").write_text(json.dumps(record, ensure_ascii=False), encoding="utf-8")
                return inventory.verify_vite_sources(dist, published, WORKSPACE, required, entry)

            self.assertEqual(verify(inputs)["checked"], len(required))
            with self.assertRaisesRegex(ValueError, "Required source is absent") as missing:
                verify([row for row in inputs if row["path"] != keyboard])
            self.assertIn(keyboard, str(missing.exception))
            stale = [{**row, "sha256": "0" * 64} if row["path"] == keyboard else row for row in inputs]
            with self.assertRaisesRegex(ValueError, "differs from the current workspace") as mismatch:
                verify(stale)
            self.assertIn(keyboard, str(mismatch.exception))


if __name__ == "__main__":
    unittest.main()
