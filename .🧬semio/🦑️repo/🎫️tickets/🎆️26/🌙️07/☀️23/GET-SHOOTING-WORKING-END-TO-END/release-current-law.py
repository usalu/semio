"""🔏️ Checks that the current core release gates source authoring before installation."""
from pathlib import Path
from types import FunctionType
from unittest import TestCase, main
from unittest.mock import patch
import runpy

TICKET = Path(__file__).resolve().parent
ENTRY = runpy.run_path(str(TICKET / "release-current-shooting.py"))
STAGE = runpy.run_path(str(TICKET / "stage-accessibility-update.py"))


class ReleaseLaw(TestCase):
    def test_source_roster_covers_the_cutter_imports(self):
        sources = ENTRY["current_sources"](STAGE)
        self.assertEqual(len(sources), len(set(sources)))
        self.assertTrue(all(path.is_file() for path in sources))
        cutter_paths = {path.parts[path.parts.index("🔪️solid-cut") + 1:] for path in sources if "🔪️solid-cut" in path.parts}
        self.assertEqual(cutter_paths, {("🟦️.ts",), ("🧩️placed", "🟦️.ts"), ("⛰️convex", "🟦️.ts"), ("📦️box-mesh", "🟦️.ts"), ("🔷️planar-mesh", "🟦️.ts"), ("🌐️sphere-source", "🟦️.ts"), ("🌐️sphere-source", "contact.ts"), ("🌐️sphere-cut", "🟦️.ts"), ("🌐️sphere-cut", "multi-cut.ts"), ("🌐️sphere-cut", "opposed-cut.ts"), ("🌐️sphere-cut", "multi-axis-cut.ts"), ("🌐️sphere-cut", "float32-hull.ts"), ("🌐️sphere-cut", "sphere-union.ts"), ("🌐️sphere-cut", "enclosed-union.ts"), ("🌐️sphere-cut", "interacting-cut.ts"), ("🌐️sphere-cut", "transverse-overlap.ts"), ("🌐️sphere-cut", "triple-cut.ts"), ("🌐️sphere-cut", "overlap-cavities.ts"), ("🕳️box-bore", "🟦️.ts"), ("🪈️cylinder-source", "🟦️.ts"), ("🧩️placed", "box-bore.ts")})
        brep_sources = {path.parts[-2] for path in sources if path.parts[-3:] in (
            ("🧊️brep", "📦️box", "🟦️.ts"), ("🧊️brep", "🔷️polyhedron", "🟦️.ts"),
        )}
        self.assertEqual(brep_sources, {"📦️box", "🔷️polyhedron"})

    def test_section_color_pins_match_both_renderer_contracts(self):
        sources = ENTRY["current_sources"](STAGE)
        native = ENTRY["current_native_sources"](STAGE)
        self.assertEqual(len(native), len(set(native)))
        self.assertTrue(all(path.is_file() for path in native))
        world = {path.parts[-2] for path in sources if "🌐️World3dHost" in path.parts}
        self.assertTrue({"🌍️scene-lanes", "🔭️scene-schema", "🧊️instance-node", "🌫️instance-opacity", "🧩️glb-surface"}.issubset(world))
        self.assertTrue(any(path.parts[-3:] == ("🖋️drawing", "📤️svg", "🟦️.ts") for path in sources))
        self.assertTrue(any(path.parts[-2:] == ("📐️line-visibility", "🟦️.ts") for path in sources))
        self.assertTrue({"📖️reading", "🧬️lane", "🧶️texture-retry", "🦵️gpu-skin"}.issubset(world))
        glb = {path.name for path in sources if path.parent.name == "solid-exchange"}
        self.assertTrue({"topology.cjs", "glb-assembly.ts", "glb-attachments.ts"}.issubset(glb))
        self.assertTrue(any(path.parts[-3:] == ("🏁️operation-settle", "📥️handoff", "intake.ts") for path in sources))
        self.assertTrue(any("🎯️interaction-options" in path.parts for path in native))
        self.assertEqual(sum("🎥️scene" in path.parts for path in native), 2)

    def test_shot_authoring_gate_prevents_installation_on_failure(self):
        calls = []
        known = ENTRY["BASELINE"]
        candidate = Path("fresh-candidate")
        checkpoint = Path("fresh-checkpoint")

        def stage(_args):
            calls.append("stage")
            return candidate, checkpoint

        def gate(args):
            cases = [args[i + 1] for i, value in enumerate(args) if value == "--case"]
            self.assertEqual(cases, ["geometry", "layer-opacity", "shot-assembly", "shot-cutter", "shot-brep", "shot-polyhedron", "shot-spheres"])
            self.assertEqual(args[args.index("--receipt-sha256") + 1], known)
            raise RuntimeError("authoring gate failed")

        stage_main = FunctionType(stage.__code__, STAGE["main"].__globals__.copy(), closure=stage.__closure__)
        helpers = {
            "release-after-native.py": {"sha": lambda _: known, "verify_stage_inputs": lambda *_: calls.append("verify"), "run": gate, "BROWSER": [], "PYTHON": []},
            "stage-accessibility-update.py": {**STAGE, "main": stage_main},
            "accept-startup-update.py": {"sha": lambda _: known, "main": lambda _: calls.append("accept")},
            "install-accepted-pages.py": {"main": lambda *_: calls.append("install")},
        }
        with patch.object(runpy, "run_path", side_effect=lambda module: helpers[Path(module).name]):
            with self.assertRaisesRegex(RuntimeError, "authoring gate failed"):
                ENTRY["main"](["--native-core-sha256", known, "--publisher", "publisher.ts", "--prior", str(TICKET / "release-current-shooting.py")])
        self.assertEqual(calls, ["stage", "verify"])


if __name__ == "__main__":
    main()
