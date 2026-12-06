"""🧪 Portable ventilation architecture cases compared with Manim geometry."""

import ast
import importlib
import json
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

import numpy as np
from manim import *

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CHAPTERS = Path(__file__).resolve().parent.parent
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))


def helpers(chapter):
    """🔬 Load authored geometry without voice timing or scene side effects."""
    tree = ast.parse((CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8"))
    names = {"_room", "_stand", "_remember", "_level", "_house_section", "_pf_house", "_y_range", "_to_scene", "_poly", "_shoelace", "_vent_room", "_open_sash", "_clip_above", "_clip_below", "_scale_marks"}
    constants = {"NEED_METRE", "WINDOW_SILL_M", "WINDOW_HEIGHT_M"}
    tree.body = [n for n in tree.body if (isinstance(n, ast.FunctionDef) and n.name in names)
                 or (isinstance(n, ast.Assign) and any(isinstance(x, ast.Name) and x.id in constants for x in ast.walk(n.targets[0])))]
    scope = dict(globals())
    scope.update(vars(VISUALS))
    scope["BODY_FONT_SIZE"] = 24
    scope["math_label"] = lambda text, size, color: Rectangle(width=0.2, height=0.1, color=color)
    exec(compile(ast.fix_missing_locations(tree), str(CHAPTERS / chapter / "🐍️.py"), "exec"), scope)
    return scope


class VentilationArchitecture(unittest.TestCase):
    """🏛️ Geometry agrees with language-neutral dimensions and the drawing engine."""

    def test_rooms_cut_windows_and_anchor_occupants(self):
        for case in CASES["rooms"]:
            with self.subTest(chapter=case["chapter"]):
                api = helpers(case["chapter"])
                center = np.array(case["center"])
                t, w, h = case["thickness"], case["width"], case["height"]
                room = api["_room"](center, w, h, t=t, window_side="both", window_y=case["window_y"], window_h=case["window_height"])
                self.assertAlmostEqual(room.width, w + t)
                self.assertAlmostEqual(room.height, h + t)
                self.assertAlmostEqual(room[1].get_top()[1], center[1] - h / 2 + t / 2)
                leaves = [part for part in room.get_family() if part.has_points() and not part.submobjects and not getattr(part, "_construction", False)]
                for part in leaves:
                    for key, expected in CASES["material"].items():
                        self.assertEqual(getattr(part, "get_" + key)(), expected)
                    for contour in part.get_subpaths():
                        np.testing.assert_allclose(contour[0], contour[-1])
                        for side in (-1, 1):
                            x = center[0] + side * w / 2
                            intersects_x = contour[:, 0].min() < x < contour[:, 0].max()
                            intersects_y = contour[:, 1].min() < case["window_y"] < contour[:, 1].max()
                            self.assertFalse(intersects_x and intersects_y)
                raster = CASES["raster"]
                camera = Camera(pixel_width=raster["pixel_width"], pixel_height=raster["pixel_height"],
                                frame_width=raster["frame_width"], frame_height=raster["frame_height"],
                                frame_center=center, background_color=raster["background"])
                camera.capture_mobjects([room])
                pixels = np.asarray(camera.get_image())[:, :, :3]
                for side in (-1, 1):
                    column = int(round((side * w / 2 / raster["frame_width"] + 0.5) * raster["pixel_width"]))
                    for fraction in raster["window_fractions"]:
                        y = case["window_y"] + fraction * case["window_height"]
                        row = int(round((0.5 - (y - center[1]) / raster["frame_height"]) * raster["pixel_height"]))
                        self.assertTrue(np.all(pixels[row - 1:row + 2, column - 1:column + 2] == 0))
                person = api["_stand"](center, h, center[0], t=t)
                target = CASES["occupant_visible_height_m"] * (h - t) / CASES["clear_storey_m"]
                figure = person.get_points_defining_boundary()
                self.assertAlmostEqual(figure[:, 1].max() - figure[:, 1].min(), target, delta=0.02 * target)
                self.assertGreaterEqual(person.height, 0.95 * target)
                self.assertLessEqual(person.height, 1.5 * target)
                self.assertAlmostEqual(person.get_bottom()[1], room[1].get_top()[1], delta=0.01 * target)

    def test_occupants_use_clear_room_metres(self):
        for case in CASES["rooms"]:
            api = helpers(case["chapter"])
            with self.subTest(chapter=case["chapter"]), patch.dict(api, {"staffage_motion": lambda cast, **kwargs: kwargs}):
                result = api["_stand"](np.array(case["center"]), case["height"], case["center"][0], t=case["thickness"])
                np.testing.assert_allclose(result["unit"], (case["height"] - case["thickness"]) / CASES["clear_storey_m"])

    def test_embedded_devices_use_the_architectural_metre(self):
        root = CHAPTERS.parents[1]
        scenes = [(CHAPTERS / "📦️volume" / "🐍️.py", "_use_glyph", "shared-mvhr-normal", {"_USE_UNIT": CASES["embedded_devices"]["mini_room_metre"]}, CASES["embedded_devices"]["mini_room_metre"]),
                  (root / "❄️cooling" / "🎬️clip" / "⚖️heating-comparison" / "🐍️.py", "_build_ahu", "ventilation-mechanical-mvhr", {"house": {"w_height": 2 * CASES["embedded_devices"]["house_storey"]}, "storey": CASES["embedded_devices"]["house_storey"], "room_metre": VISUALS.room_metre}, CASES["embedded_devices"]["house_storey"] / CASES["embedded_devices"]["clear_storey_m"])]
        scenes.append((root / "❄️cooling" / "🎬️clip" / "⚖️heating-comparison" / "🐍️.py", "_build_ahu", "physics-fundamentals-evaporator", {"metres": CASES["embedded_devices"]["house_storey"] / CASES["embedded_devices"]["clear_storey_m"]}, CASES["embedded_devices"]["house_storey"] / CASES["embedded_devices"]["clear_storey_m"]))
        for path, function, cast, scope, expected in scenes:
            tree = ast.parse(path.read_text(encoding="utf-8"))
            body = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == function)
            call = next(node for node in ast.walk(body) if isinstance(node, ast.Call) and node.args and isinstance(node.args[0], ast.Constant) and node.args[0].value == cast)
            unit = next(keyword.value for keyword in call.keywords if keyword.arg == "unit")
            np.testing.assert_allclose(eval(compile(ast.Expression(unit), str(path), "eval"), scope), expected)

    def test_scale_labels_stay_in_the_frame(self):
        api = helpers("📦️volume")
        api["math_label"] = lambda *args, **kwargs: Text("Passive house with ventilation system " * 3, font_size=36)
        case = CASES["scale_labels"]
        _, labels, _ = api["_scale_marks"]({"x": 0, "y_of": lambda value: value}, [(1, "long", WHITE)], x_text=case["x_text"])
        self.assertLessEqual(labels[0].get_right()[0], config.frame_width / 2 - case["safe_margin"] + 1e-6)
        source = (CHAPTERS / "📦️volume" / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn(r'tr(r"\text{' + case["expected_en"] + r'} \approx 0.5"', source)

    def test_small_symbolic_rooms_without_windows(self):
        for chapter in ("🪟️natural", "⚙️mechanical"):
            room = helpers(chapter)["_room"](ORIGIN, 1.0, 0.62, t=0.07)
            self.assertAlmostEqual(room.width, 1.07)
            self.assertAlmostEqual(room.height, 0.69)
        case = CASES["need_room"]["symbolic"]
        room = VISUALS.room_shell(ORIGIN, case["clear_w"], case["clear_h"], wall=case["wall"], slab=case["slab"], layered=False)
        self.assertAlmostEqual(room.width, case["clear_w"] + 2 * case["wall"])
        self.assertAlmostEqual(room.height, case["clear_h"] + 2 * case["slab"])

    def test_need_room_has_real_wall_floor_and_ceiling_thicknesses(self):
        case = CASES["need_room"]
        api = helpers(case["chapter"])
        for name, key in (("NEED_METRE", "metre"), ("WINDOW_SILL_M", "window_sill_m"), ("WINDOW_HEIGHT_M", "window_height_m")):
            self.assertAlmostEqual(api[name], case[key])
        for name, key in (("ROOM_WALL_M", "wall_m"), ("ROOM_CEILING_M", "ceiling_m"), ("ROOM_FLOOR_M", "floor_m")):
            self.assertAlmostEqual(getattr(VISUALS, name), case[key])
        self.assertEqual(tuple(VISUALS.ROOM_CLEAR_M), tuple(case["clear_m"]))
        for chapter in case["chapters"]:
            text = (CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8")
            self.assertIn("room_occupants", text)
            self.assertIn("breath_paths", text)
        k = case["metre"]
        center, (w, h) = np.array(case["center"], dtype=float), (case["clear_m"][0] * k, case["clear_m"][1] * k)
        wall, floor, ceiling = case["wall_m"] * k, case["floor_m"] * k, case["ceiling_m"] * k
        room = VISUALS.room_shell(center, w, h, wall=wall, slab=floor, ceiling=ceiling, window_side="both",
                                  window_y=center[1] + 0.2, window_h=case["window_height_m"] * k)
        self.assertAlmostEqual(room.width, w + 2 * wall)
        self.assertAlmostEqual(room.height, h + floor + ceiling)
        self.assertAlmostEqual(room[1].get_top()[1], center[1] - h / 2)
        self.assertAlmostEqual(room.get_bottom()[1], center[1] - h / 2 - floor)
        self.assertAlmostEqual(room.get_top()[1], center[1] + h / 2 + ceiling)
        self.assertGreater(wall, floor)
        self.assertGreater(ceiling, floor)

    def test_room_occupants_work_sit_and_talk_clear_of_the_open_windows_with_breath_at_the_mouth(self):
        case = CASES["need_room"]
        for k in (case["metre"], case["volume_metre"]):
            calls = []
            record = lambda kind: (lambda cast, **kwargs: calls.append((kind, cast, kwargs)) or Rectangle(width=0.1, height=0.1))
            with patch.object(VISUALS, "staffage_motion", record("motion")), patch.object(VISUALS, "staffage", record("still")):
                result = VISUALS.room_occupants(0.0, 0.0, k)
            self.assertEqual(len(calls), case["occupants"])
            self.assertEqual(len({cast for _, cast, _ in calls}), case["occupants"])
            self.assertTrue(all(kwargs["unit"] == k for _, _, kwargs in calls))
            xs = result["xs"]
            self.assertEqual(xs, sorted(xs))
            swing, width = case["swing_m"] * k, case["clear_m"][0] * k
            self.assertGreater(min(xs), swing)
            self.assertLess(max(xs), width - swing)
            talker, listener = calls[-2][2], calls[-1][2]
            self.assertFalse(talker["mirror"])
            self.assertTrue(listener["mirror"])
            for (mouth, direction), x in zip(result["mouths"], xs):
                self.assertGreater(mouth[1], 0.9 * k)
                self.assertLess(abs(mouth[0] - x), 0.3 * k)
                self.assertIn(direction, (-1.0, 1.0))
            paths = VISUALS.breath_paths(result["mouths"], k)
            self.assertEqual(len(paths), case["occupants"])
            for path, (mouth, direction) in zip(paths, result["mouths"]):
                np.testing.assert_allclose(path.get_start(), mouth, atol=1e-6)
                self.assertAlmostEqual((path.get_end()[0] - mouth[0]) * direction, case["breath_reach_m"] * k, places=6)

    def test_small_stack_inlet_stays_above_floor(self):
        room = helpers("🪟️natural")["_room"]([-2.9, -0.45, 0], 4.2, 1.7,
                                            window_side="left", window_y=-0.85, window_h=0.60)
        self.assertLess(room[1].get_top()[1], -0.85 - 0.30)

    def test_volume_house_uses_closed_material_and_real_apertures(self):
        api = helpers("📦️volume")
        case = CASES["house"]
        model = api["_house_section"]()
        drawn = api["_pf_house"](model, case["origin"], case["scale"])
        self.assertIn("material", drawn)
        for part in drawn["material"]:
            self.assertEqual(part.get_fill_opacity(), 1)
            for contour in part.get_subpaths():
                np.testing.assert_allclose(contour[0], contour[-1])
        self.assertEqual(len(drawn["windows"]), 4)
        for win in drawn["windows"]:
            self.assertAlmostEqual(win["wall"], model["wall"] * case["scale"])

    def test_closeup_radiator_scales_and_clears_floor(self):
        case = CASES["radiator"]
        api = helpers(case["chapter"])
        room = api["_vent_room"](case["origin_x"], case["floor_y"], case["units_per_m"], "test", VISUALS.P_CYAN)
        rad = room["rad"]
        k = case["units_per_m"]
        self.assertAlmostEqual(rad.height, case["height_m"] * k, delta=0.03 * rad.height)
        self.assertAlmostEqual(rad.height, VISUALS.staffage_height("ventilation-natural-radiator-on-mirrored") * k, delta=0.03 * rad.height)
        self.assertAlmostEqual(rad.get_bottom()[1], case["floor_y"] + case["floor_clearance_m"] * k, delta=0.1 * case["floor_clearance_m"] * k)
        self.assertLess(rad.get_top()[1], room["sill"])
        self.assertLess(rad[0].get_left()[0], room["x_in"])
        self.assertGreater(rad[0].get_left()[0], room["x_in"] - 0.4 * k)

    def test_particle_path_arrows_stay_hidden_while_geometry_remains(self):
        case = CASES["particle_path_arrows"]
        path = VISUALS.smooth_path([[-1.0, 0.0, 0.0], [0.0, 0.2, 0.0], [1.0, 0.0, 0.0]])
        shown = VISUALS.flow_guides([path], VISUALS.P_CYAN, opacity=0.3, visible=True)
        hidden = VISUALS.flow_guides([path], VISUALS.P_CYAN, opacity=0.3, visible=False)
        self.assertGreater(shown[0].get_stroke_opacity(), case["max_stroke_opacity_when_hidden"])
        self.assertGreater(shown[0].tip.get_fill_opacity(), case["max_tip_fill_opacity_when_hidden"])
        self.assertEqual(hidden[0].get_stroke_opacity(), case["max_stroke_opacity_when_hidden"])
        self.assertEqual(hidden[0].tip.get_fill_opacity(), case["max_tip_fill_opacity_when_hidden"])
        self.assertEqual(len(shown.submobjects), len(hidden.submobjects))
        for chapter in case["chapters"]:
            source = (CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8")
            with self.subTest(chapter=chapter):
                self.assertIn("visible: bool = False", source)
                self.assertIn("return _manim_module.flow_guides(*args, visible=visible, **kwargs)", source)
        natural = next(CHAPTERS.glob("*natural*/🐍️.py")).read_text(encoding="utf-8")
        self.assertIn("inlet_arrow.set_opacity(0)", natural)
        self.assertIn("outlet_arrow.set_opacity(0)", natural)


if __name__ == "__main__":
    unittest.main()
