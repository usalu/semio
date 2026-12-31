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
    def test_scene_query_and_raster_contract_inputs_are_required(self):
        scene = '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene'
        query = f"{scene}/🎨️paint/📋️prepare/🎯️query"
        native = (
            f"{scene}/👁️view/🦀️.rs",
            f"{scene}/🧵️mounted/🦀️.rs",
            f"{scene}/📦️canvas-output/🦀️.rs",
            f"{scene}/📦️canvas-output/📐artboard-work/🦀️.rs",
            f"{scene}/📦️canvas-output/🖼framing-work/🦀️.rs",
            f"{scene}/📦️canvas-output/📦owned-lane/🦀️.rs",
            str(Path(scene).parents[1] / "✏️editor/🖥️play-app/🔍️raster-quality/🦀️.rs"),
            f"{query}/🦀️.rs",
            f"{query}/🎚️masked-crossing/🦀️.rs",
            f"{query}/🪢️lasso/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎛️handles/🌈️gradient/🦀️.rs",
            "🧰️framework/🔨️modules/🔲️pixels/🖼️image/📜️contract/🦀️.rs",
            "🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/✨️effect/🦀️.rs",
            "🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs",
            "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens/🦀️.rs",
        )
        for path in native:
            self.assertIn(path, POLICY["native"])
        local_selection = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️local-select/🟦️.ts"
        self.assertIn(local_selection, POLICY["vite"])
        canvas = Path(local_selection).parents[1]
        for path in (canvas / "🎯️keyboard-cursor/🟦️.tsx", canvas / "🗂️layers-session/🟦️.ts"):
            self.assertIn(path.as_posix(), POLICY["vite"])
        for path in ('🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx', '🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts'):
            self.assertIn(path, POLICY["vite"])
        required = tuple(POLICY["native"])
        rows = [[path, fingerprint(WORKSPACE, path)["sha256"]] for path in required]
        for source in native:
            with self.subTest(source=source):
                stale = [[path, "0" * 64 if path == source else digest] for path, digest in rows]
                with self.assertRaisesRegex(ValueError, "does not match the current workspace") as mismatch:
                    inventory.verify_draw_sources(roster(stale), WORKSPACE, required)
                self.assertIn(source, str(mismatch.exception))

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

    def test_vite_authority_rejects_an_omitted_or_stale_input_module(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        required = tuple(POLICY["vite"])
        inputs = [fingerprint(WORKSPACE, path) for path in sorted(required, key=str.encode)]
        modules = (
            "🎯️keyboard-cursor/🟦️.tsx", "🎨️react-renderer/🟦️.tsx", "👆️gesture/🟦️.ts",
            "🧭️open-with/🟦️.tsx", "📋️clipboard-activation/🟦️.ts", "🖼️media-clipboard/🟦️.ts",
            "🧭️open-with/📋️clipboard-source.json",
            "🌐️browser-store/📄️files/🟦️.ts", "📚️DocumentLibrary/📄️files/🟦️.ts",
            "📚️DocumentLibrary/🪝️shell/🟦️.tsx", "📚️DocumentLibrary/🧬️schema/🔣️.json",
            "🟠️context-menu/🟦️.tsx", "🛟️browser-recovery/🟦️.tsx", "🛟️browser-recovery/📚️library/🟦️.ts",
            "🛟️browser-recovery/🟦️.ts",
            "📐️Canvas2dHost/🔤️text-overlay/🟦️.tsx",
            "⌨️editor-input/🟦️.ts",
        )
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
            for module in modules:
                source = next(path for path in required if path.endswith(module))
                with self.subTest(source=source):
                    with self.assertRaisesRegex(ValueError, "Required source is absent") as missing:
                        verify([row for row in inputs if row["path"] != source])
                    self.assertIn(source, str(missing.exception))
                    stale = [{**row, "sha256": "0" * 64} if row["path"] == source else row for row in inputs]
                    with self.assertRaisesRegex(ValueError, "differs from the current workspace") as mismatch:
                        verify(stale)
                    self.assertIn(source, str(mismatch.exception))


if __name__ == "__main__":
    unittest.main()
