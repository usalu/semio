"""🧪 Heating conduction comparison caption fits the display."""
import ast
import importlib
import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
FONTS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CONDUCTION = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.🧱️conduction.🐍️")


class ConductionCaption(unittest.TestCase):
    """📏 The English comparison fits the course caption box."""

    def test_comparison(self):
        tree = ast.parse((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"))
        scene = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat4_WattVergleich")
        assignment = next(node for node in scene.body if isinstance(node, ast.Assign) and any(isinstance(target, ast.Name) and target.id == "NARRATION" for target in node.targets))
        caption = next(row[1] for row in ast.literal_eval(assignment.value) if row[0] == "compare")
        self.assertEqual(caption, CASES["caption"])
        self.assertGreater(VISUALS.caption_bar(caption).width, 0)

    def test_the_hundred_watt_person_sits(self):
        case, person = CASES["personReference"], CONDUCTION._devices("person", 1, 0.0, 0.0)[0]
        self.assertLess(person.height / CONDUCTION.TRUE_METRE, case["maxHeightM"])
        self.assertGreater(person.width / CONDUCTION.TRUE_METRE, case["minWidthM"])

    def test_wall_sections_are_gone_before_the_devices_show(self):
        from manim import FadeIn, Rectangle, Scene, VGroup
        case = CASES["sectionsToDevices"]
        scene = Scene()
        sections = [VGroup(Rectangle(width=0.4, height=1.6, fill_opacity=0.45).move_to([x, 1.1, 0.0])) for x in (-4.5, 0.0, 4.5)]
        details = VGroup(*[VGroup(Rectangle(width=0.1, height=0.1).move_to(s)) for s in sections])
        reads = [VISUALS.math_label("R", [x, -0.07, 0.0]) for x in (-4.5, 0.0, 4.5)]
        devices = VGroup(*[CONDUCTION._devices(kind, 1, x, 0.3) for kind, x in (("toaster", -4.5), ("person", 0.0), ("tealight", 4.5))])
        ground = CONDUCTION._ground_line(0.3)
        scene.add(*sections, details, *reads)
        moves = CONDUCTION._sections_to_devices(CONDUCTION._morph.stage(scene, CONDUCTION.TRANSITIONS), sections, details, reads, devices, ground)
        self.assertEqual({move.run_time for move in moves}, {case["runTime"]})
        for move in moves:
            move._setup_scene(scene)
            move.begin()
        drawn = {id(m) for m in scene.get_mobject_family_members()}
        self.assertFalse({id(m) for group in (*sections, details) for m in group.get_family() if len(m.points)} & drawn)
        level = lambda mob: max(max(m.get_fill_opacity(), m.get_stroke_opacity()) for m in mob.get_family() if len(m.points))
        swap, rest = moves[0], moves[1:]
        self.assertEqual(sum(isinstance(move, FadeIn) for move in rest), 1)
        swap.interpolate(1.0)
        toaster = max((m for m in VISUALS._travellers(swap)[0][1].get_family() if len(m.points) and m.get_fill_opacity() > 0.5), key=lambda m: m.width * m.height)
        red, _, blue = toaster.get_fill_color().to_rgb()
        self.assertGreater(red, blue, case["arrivesWarm"])
        for alpha in case["alphas"]:
            for move in moves:
                move.interpolate(alpha)
            pairs = [mob.submobjects for mob in VISUALS._travellers(swap)]
            self.assertTrue(pairs)
            early = [*[pair[0] for pair in pairs], *[move.mobject for move in rest if not isinstance(move, FadeIn)]]
            late = [*[pair[1] for pair in pairs], *[move.mobject for move in rest if isinstance(move, FadeIn)]]
            for mob in late if alpha < 0.5 else early:
                with self.subTest(alpha=alpha):
                    self.assertLess(level(mob), case["invisible"])
            self.assertTrue(any(level(mob) > case["invisible"] for mob in (early if alpha < 0.5 else late)))
        for move in moves:
            move.finish()
            move.clean_up_from_scene(scene)
        shown = {id(m) for m in scene.get_mobject_family_members()}
        for gone in (*sections, details, *reads):
            self.assertFalse({id(m) for m in gone.get_family() if len(m.points)} & shown)
        self.assertIn(id(devices[1]), shown)

    def test_bridge_names_fit_before_dimension_values(self):
        tree = ast.parse((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"))
        scene = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat6_Waermebruecken")
        assignment = next(node for node in ast.walk(scene) if isinstance(node, ast.Assign) and any(isinstance(target, ast.Name) and target.id == "names" for target in node.targets))
        for language, labels in CASES["bridgeNames"].items():
            selected = eval(compile(ast.Expression(assignment.value), "<bridge names>", "eval"), {"tr": lambda en, de: en if language == "en" else de})
            self.assertEqual(list(selected.values()), labels)
            for label in labels:
                with self.subTest(language=language, label=label):
                    text = FONTS.body_text(label, font_size=FONTS.LABEL_FONT_SIZE, color="#ffffff")
                    self.assertLess(text.width, CASES["maxNameWidth"])


    def test_flat_formula_handoff_drops_before_appear(self):
        tree = ast.parse((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"))
        scene = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat6_Waermebruecken")
        source = ast.dump(scene)
        case = CASES["flatFormulaHandoff"]
        for forbidden in case["forbidden"]:
            self.assertNotIn(forbidden, source)
        for required in case["required"]:
            self.assertIn(required, source)


    def test_bridge_method_notes_clear_formula_band(self):
        import os
        os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "de")
        case = CASES["bridgeMethodLayout"]
        tree = ast.parse((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"))
        scene = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat6_Waermebruecken")
        source = ast.get_source_segment((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"), scene) or ""
        self.assertIn(f"base_y, k_h = {case['baseY']}, {case['kH']}", source)
        self.assertIn(f"base_y - {case['labelOffset']}", source)
        self.assertIn(f"base_y - {case['noteOffset']}", source)
        note_bottom = case["baseY"] - case["noteOffset"] - 0.12
        formula_top = VISUALS.math_panel([
            ("h", r"H", "#ffffff"), (None, "=", "#ffffff"), ("ua", r"U", "#ffffff"),
            (None, "+", "#ffffff"), ("du", r"D", "#ffffff"),
        ])[1].get_top()[1]
        self.assertGreaterEqual(note_bottom - formula_top, case["minNoteToFormulaGap"])


    def test_wool_draws_air_pockets_without_fibre_lines(self):
        source = (Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8")
        for needle in CASES["wool"]["forbid"]:
            self.assertNotIn(needle, source)

    def test_cube_size_label_clears_formula_panel(self):
        case = CASES["cubeLayout"]
        box = CONDUCTION._u_panel()[1]
        label = VISUALS.math_label(r"1\,\mathrm{m}", CONDUCTION.U_TILE_ORIGIN - [0.0, CONDUCTION.U_TILE_LABEL_DROP, 0.0], size=CONDUCTION.LABEL_FONT_SIZE)
        self.assertGreaterEqual(label.get_bottom()[1] - box.get_top()[1], case["minLabelToFormulaGap"])
        for key, *texts in CONDUCTION.Beat3_UWertUndGradient.NARRATION:
            for text in texts if key in case["boxClauses"] else ():
                with self.subTest(clause=key, text=text[:24]):
                    self.assertGreaterEqual(box.get_bottom()[1] - VISUALS.caption_bar(text).get_top()[1], case["minCaptionGap"])


if __name__ == "__main__":
    unittest.main()
