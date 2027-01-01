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

    def test_draw_optimized_core_requires_the_common_optimizer_tool_identity(self):
        fixture = json.loads((WORKSPACE / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🧫️fixtures/optimizer-tools.json").read_bytes())
        base = "semio_hub_draw_component"
        core = f"{base}.core.wasm"
        source = {"bytes": 20, "sha256": "1" * 64}
        optimized = {"bytes": 12, "sha256": "2" * 64}
        envelope = {
            "transpile": {"key": {"tools": {"base": base}}, "files": [{"path": core, **source}]},
            "optimization": "applied",
        }
        for row in fixture["cases"]:
            with self.subTest(tools=row["tools"]):
                receipt = {**envelope, "optimized": [{"core": core, "observation": {
                    "key": {"inputs": {"core": source["sha256"]}, "tools": row["tools"]},
                    "files": [{"path": "core.wasm", **optimized}],
                }}]}
                if row["valid"]:
                    self.assertEqual(inventory.selected_draw_cores(receipt, base), {core: optimized})
                else:
                    with self.assertRaisesRegex(ValueError, "optimization tool identity"):
                        inventory.selected_draw_cores(receipt, base)
        self.assertEqual(inventory.selected_draw_cores({**envelope, "optimization": "omitted", "optimized": []}, base), {core: source})

    def test_shared_public_assets_bind_source_issued_and_packaged_bytes(self):
        law = json.loads((TICKET / "draw-vite-public-assets.json").read_bytes())
        for case in law["cases"]:
            with self.subTest(case=case["name"]), TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
                workspace = Path(directory)
                source = workspace / "🧰️framework/🔨️modules"
                for name, value in law["files"].items():
                    target = source / name
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_text(value)
                issued = {name: fingerprint(source, name) for name in law["files"]}
                published = {name: {**row, "start": False} for name, row in issued.items()}
                name = next(iter(issued))
                change = case["change"]
                if change == "source":
                    (source / name).write_bytes(b"byte altered font")
                elif change == "missing-source":
                    (source / name).unlink()
                elif change == "published":
                    published[name]["sha256"] = "0" * 64
                elif change == "unissued":
                    issued.pop(name)
                elif change == "omitted":
                    published.pop(name)
                if case["valid"]:
                    self.assertEqual(inventory.verify_public_assets(workspace, issued, published), len(issued))
                else:
                    with self.assertRaises(ValueError):
                        inventory.verify_public_assets(workspace, issued, published)

    def test_vite_receipt_binds_the_run_to_its_exact_generation(self):
        law = json.loads((TICKET / "draw-vite-generation.json").read_bytes())
        producer = POLICY["viteProducer"]
        for case in law["cases"]:
            with self.subTest(case=case["name"]), TemporaryDirectory(dir=TICKET / "🗑️generated") as directory:
                workspace = Path(directory)
                dist = workspace / "out"
                for name, value in law["files"].items():
                    target = dist / name
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_text(value)
                custody = dist / ".semio-artifact.json"
                custody.write_text(json.dumps({"version": 1, "owner": "os-dev:draw:react", "files": sorted(law["files"])}))
                paths = sorted([*law["files"], custody.name])
                record = {"version": 1, **producer, "state": "finished", "exitCode": 0}
                artifact = {"version": 1, "path": str(dist), "owner": "os-dev:draw:react", "files": [fingerprint(dist, name) for name in paths]}
                change = case["change"]
                if change == "directory":
                    artifact["path"] = str(workspace / "different")
                elif change == "owner":
                    artifact["owner"] = "os-dev:other:react"
                elif change == "command":
                    record["command"] = "repo tools verify"
                elif change == "failed":
                    record["exitCode"] = 1
                elif change in ("output", "witness", "custody", "extra"):
                    file = {"output": "assets/main.js", "witness": ".semio-vite-sources.json", "custody": custody.name, "extra": "assets/extra.js"}[change]
                    (dist / file).write_text("bytes from a later writer")
                run = workspace / ".cache" / "f" / "runs" / producer["id"]
                run.mkdir(parents=True)
                (run / "run.json").write_text(json.dumps(record))
                log = json.dumps({"browserArtifact": artifact}) + "\n"
                (run / "output.log").write_text("Linked 100 modules\n" + log * {"absent": 0, "duplicate": 2}.get(change, 1))
                if case["valid"]:
                    self.assertEqual(list(inventory.verify_vite_producer(workspace, dist, producer)), paths)
                else:
                    with self.assertRaises(ValueError):
                        inventory.verify_vite_producer(workspace, dist, producer)

    def test_native_authority_checks_bound_transitive_files_and_absent_probes(self):
        law = json.loads((TICKET / "draw-bound-source-closure.json").read_bytes())
        rows = [[path, hashlib.sha256(value.encode()).hexdigest() if value is not None else None]
                for path, value in law["recorded"].items()]
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        for case in law["cases"]:
            with self.subTest(case=case["name"]), TemporaryDirectory(dir=generated) as directory:
                worktree = Path(directory)
                for name, value in case["files"].items():
                    path = worktree / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(value)
                if case["changed"]:
                    with self.assertRaisesRegex(ValueError, "does not match the current workspace") as mismatch:
                        inventory.verify_draw_sources(roster(rows), worktree, (law["required"],))
                    for path in case["changed"]:
                        self.assertIn(path, str(mismatch.exception))
                else:
                    self.assertEqual(inventory.verify_draw_sources(roster(rows), worktree, (law["required"],))["checked"], len(rows))


    def test_native_authority_rejects_stale_draw_modules(self):
        scene = '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene'
        query = f"{scene}/🎨️paint/📋️prepare/🎯️query"
        native = (
            f"{scene}/👁️view/🦀️.rs",
            str(Path(scene).parents[1] / "🎨️paint/🦀️.rs"),
            str(Path(scene).parents[1] / "🧬️schema/🎨️fill/🎨️sampling/🦀️.rs"),
            str(Path(scene).parents[1] / "🧬️schema/✅️validation/🦀️.rs"),
            str(Path(scene).parents[1] / "🧬️schema/🎬️scene/📋️prepare/🦀️.rs"),
            str(Path(scene).parents[1] / "🧬️schema/🎬️scene/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs"),
            str(Path(scene).parents[1] / "🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"),
            str(Path(scene).parents[1] / "🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🦀️.rs"),
            str(Path(scene).parents[1] / "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs"),
            str(Path(scene).parents[1] / "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/🧵️write/🦀️.rs"),
            str(Path(scene).parents[1] / "✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs"),
            str(Path(scene).parents[1] / "✏️editor/🎮️commands/🦀️.rs"),
            str(Path(scene).parents[1] / "✏️editor/🎮️commands/🪜️commands-2/🦀️.rs"),
            str(Path(scene).parents[1] / "🧬️schema/🌳️layer-tree/🦀️.rs"),
            str(Path(scene).parents[1] / "✏️editor/🎮️commands/🖌️style-transfer/🦀️.rs"),
            str(Path(scene).parents[1] / "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs"),
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🧱️pattern/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs",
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

    def test_native_draw_requires_borrowed_pattern_projection_and_shared_contract(self):
        for path in (
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🦀️.rs",
            "🧰️framework/🔨️modules/🚪️io/🔌️ports/🧩️admission/🧵️vector/🦀️.rs",
        ):
            with self.subTest(path=path):
                self.assertIn(path, POLICY["native"])

    def test_stroke_paint_requires_the_command_dispatch_and_model(self):
        for suffix in (
            "🧬️schema/🎨️fill/🦀️.rs",
            "🧬️schema/🎨️fill/🖌️stroke-paint/🦀️.rs",
            "✏️editor/🎮️commands/🖌️edit-stroke-paint/🦀️.rs",
            "✏️editor/🎮️commands/🎨️edit-fill/🦀️.rs",
            "✏️editor/🎮️commands/🦀️.rs",
            "✏️editor/🦀️.rs",
            "✏️editor/🌉️args-bridge/🦀️.rs",
            "✏️editor/🛂️manifest/🦀️.rs",
            "✏️editor/🧾️bounded-commands/🦀️.rs",
            "✏️editor/🔏️proof-catalogs/🦀️.rs",
        ):
            with self.subTest(path=suffix):
                self.assertIn(f"✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/{suffix}", POLICY["native"])

    def test_direct_gradient_handles_require_the_paint_option_preview_and_gesture(self):
        for path in (
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎛️handles/🌈️gradient/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs",
            "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🛠️canvas-tool/🦀️.rs",
        ):
            with self.subTest(path=path):
                self.assertIn(path, POLICY["native"])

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

    def test_vite_authority_checks_consumed_raw_text_and_entry_html(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as scratch:
            workspace = Path(scratch)
            dist = workspace / "out"
            entry = "assets/draw-fixture.js"
            (dist / entry).parent.mkdir(parents=True)
            (dist / entry).write_bytes(b"export const draw = true;")
            output = fingerprint(dist, entry)
            published = {entry: {**output, "start": True}}
            (dist / ".semio-artifact.json").write_text(json.dumps({"files": [entry, ".semio-vite-sources.json"]}))
            sources = {"index.html": b"<main>A</main>", "raw-drawing-note.txt": b"canvas A"}
            for name, value in sources.items():
                (workspace / name).write_bytes(value)
            record = {"version": 2, "owner": "os-dev:draw:react", "inputs": [fingerprint(workspace, path) for path in sources],
                      "outputs": [output], "startup": [entry]}
            (dist / ".semio-vite-sources.json").write_text(json.dumps(record))
            def verify():
                return inventory.verify_vite_sources(dist, published, workspace, (), entry)

            self.assertEqual(verify()["checked"], 2)
            for name, original in sources.items():
                (workspace / name).write_bytes(original.replace(b"A", b"B"))
                with self.assertRaisesRegex(ValueError, "differs from the current workspace") as mismatch:
                    verify()
                self.assertIn(name, str(mismatch.exception))
                (workspace / name).write_bytes(original)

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
            "📚️DocumentLibrary/💾️save-state/🟦️.tsx",
            "📐️Canvas2dHost/🔶️scene/🟦️.tsx", "📐️Canvas2dHost/🧭️navigation/🟦️.ts",
            "🏛️ShellHost/⚡️host-effects/🟦️.ts",
            "🟠️context-menu/🟦️.tsx", "🛟️browser-recovery/🟦️.tsx", "🛟️browser-recovery/📚️library/🟦️.ts",
            "🛟️browser-recovery/🟦️.ts",
            "📐️Canvas2dHost/🔤️text-overlay/🟦️.tsx",
            "⌨️editor-input/🟦️.ts",
            "🫥️pending-picture/🟦️.ts", "🫥️pending-picture/🧬️schema/🔣️.json",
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
