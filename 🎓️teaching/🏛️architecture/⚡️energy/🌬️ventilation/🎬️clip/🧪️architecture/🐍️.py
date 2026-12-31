"""🧪 Portable ventilation architecture cases compared with Manim geometry."""

import ast
import importlib
import json
import re
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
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
    names = {"_room", "_stand", "_remember", "_level", "_house_section", "_pf_house", "_y_range", "_to_scene", "_poly", "_shoelace", "_vent_room", "_open_sash", "_clip_above", "_clip_below", "_scale_marks", "_icon_living", "_room_lamp", "_furnish_pf_house", "_house"}
    constants = {"NEED_METRE", "WINDOW_SILL_M", "WINDOW_HEIGHT_M", "CROSS_LIVING", "CROSS_METRE", "CROSS_FLOOR_Y", "CROSS_ROWS_M", "WINDOW_LIVING"}
    tree.body = [n for n in tree.body if (isinstance(n, ast.FunctionDef) and n.name in names)
                 or (isinstance(n, ast.Assign) and any(isinstance(x, ast.Name) and x.id in constants for x in ast.walk(n.targets[0])))]
    scope = dict(globals())
    scope.update(vars(VISUALS))
    scope["_manim_module"] = VISUALS
    scope["BODY_FONT_SIZE"] = 24
    scope["math_label"] = lambda text, size, color: Rectangle(width=0.2, height=0.1, color=color)
    exec(compile(ast.fix_missing_locations(tree), str(CHAPTERS / chapter / "🐍️.py"), "exec"), scope)
    return scope


class ZoneLabelLanguage(unittest.TestCase):
    """🌍 Every zone label of the need chapter goes through tr(), so an English render shows no German word."""

    def test_zone_label_arguments_are_translated_pairs(self):
        tree = ast.parse((CHAPTERS / "❓️need" / "🐍️.py").read_text(encoding="utf-8"))
        calls = [node for node in ast.walk(tree) if isinstance(node, ast.Call) and getattr(node.func, "id", "") == "zone_labels"]
        self.assertGreaterEqual(len(calls), 2)
        for call in calls:
            for argument in call.args[:2]:
                self.assertTrue(isinstance(argument, ast.Call) and getattr(argument.func, "id", "") == "tr", ast.unparse(call))


def _placeholder():
    return Rectangle(width=0.1, height=0.1)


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
                  (root / "❄️cooling" / "🎬️clip" / "⚖️heating-comparison" / "🐍️.py", "_build_ahu", "ventilation-mechanical-mvhr", {"house": {"w_height": 2 * CASES["embedded_devices"]["house_storey"]}, "storey": CASES["embedded_devices"]["house_storey"], "metres": VISUALS.room_metre(CASES["embedded_devices"]["house_storey"]), "room_metre": VISUALS.room_metre}, CASES["embedded_devices"]["house_storey"] / CASES["embedded_devices"]["clear_storey_m"])]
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

    def test_four_figures_each_do_something_with_breath_at_the_mouth(self):
        case = CASES["need_room"]
        for k in (case["metre"], case["volume_metre"]):
            calls = []
            record = lambda kind: (lambda cast, **kwargs: calls.append((kind, cast, kwargs)) or _placeholder())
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
        self.assertNotIn("inlet_arrow", natural)
        self.assertNotIn("outlet_arrow", natural)


class VentilationStaffage(unittest.TestCase):
    """🛋️ Rooms are inhabited at true metres: figures stand on the real floor, furniture is placed by its drawn bounds and stays clear of the air paths."""

    @staticmethod
    def catalog_asset(asset):
        folder = next(CHAPTERS.parents[2].glob(f"🧍️staffage/🗂️catalog/*/{asset}"))
        return json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]["dimensions"]

    def test_outline_metre_and_floor_match_the_drawn_real_room(self):
        case = CASES["outline"]
        for chapter in case["chapters"]:
            api = helpers(chapter)
            for height in case["heights"]:
                with self.subTest(chapter=chapter, height=height):
                    center = np.array([0.0, case["centerY"], 0.0])
                    room = api["_room"](center, 4.0, height, real=True)
                    metre = VISUALS.outline_metre(height)
                    floor_top = VISUALS.outline_floor_y(center[1], height)
                    self.assertAlmostEqual(room[1].get_top()[1], floor_top, places=6)
                    self.assertAlmostEqual(floor_top + (case["clearM"] + VISUALS.ROOM_CEILING_M) * metre, room.get_top()[1], places=6)
                    self.assertAlmostEqual(room.height, height, places=6)

    def test_standing_person_in_a_real_room_is_a_true_adult_on_the_floor(self):
        case = CASES["outline"]
        for chapter in case["chapters"]:
            api = helpers(chapter)
            for height in case["heights"]:
                with self.subTest(chapter=chapter, height=height), patch.dict(api, {"staffage_motion": lambda cast, **kwargs: kwargs}):
                    center = np.array([0.0, case["centerY"], 0.0])
                    result = api["_stand"](center, height, 0.0, real=True)
                    np.testing.assert_allclose(result["unit"], VISUALS.outline_metre(height))
                    self.assertAlmostEqual(result["anchor"][1], VISUALS.outline_floor_y(center[1], height), places=6)
                    low, high = case["personFractionOfClear"]
                    self.assertTrue(low <= VISUALS.staffage_height(case["standingCast"]) / case["clearM"] <= high)

    def test_furnish_places_pieces_by_their_drawn_bounds_at_catalog_size(self):
        case = CASES["furnishing"]
        for cast, expected in case["casts"].items():
            dims = self.catalog_asset(expected["asset"])
            for edge in ("left", "right"):
                with self.subTest(cast=cast, edge=edge):
                    piece = VISUALS.furnish(cast, case["metre"], case["floorY"], **{edge: case["edgeX"]})
                    np.testing.assert_allclose([dims["heightM"], dims["widthM"]], [expected["heightM"], expected["widthM"]])
                    drawn = np.array([[p[0], p[1]] for member in piece.family_members_with_points() for p in member.points])
                    self.assertAlmostEqual(drawn[:, 0].min() if edge == "left" else drawn[:, 0].max(), case["edgeX"], delta=case["tolerance"])
                    self.assertAlmostEqual(drawn[:, 1].max() - case["floorY"], expected["heightM"] * case["metre"], delta=case["tolerance"])
                    self.assertAlmostEqual(drawn[:, 0].max() - drawn[:, 0].min(), expected["widthM"] * case["metre"], delta=case["tolerance"])
                    self.assertAlmostEqual(drawn[:, 1].min(), case["floorY"], delta=case["tolerance"])

    def test_house_occupants_sit_inside_their_storeys_at_the_house_metre(self):
        case = CASES["furnishing"]
        house = VISUALS.house_section(np.array(case["houseCenter"]), scale=case["houseScale"])
        result = VISUALS.furnish_house(house)
        metre = VISUALS.room_metre(house["storey_height"])
        floors = (house["y_f"], float(house["level_1"].get_top()[1]))
        low, high = case["seatedTopM"]
        for (x0, x1, top), piece, floor in zip(result["boxes"], result["pieces"], floors):
            with self.subTest(floor=floor):
                self.assertGreaterEqual(x0, house["x_l"])
                self.assertLessEqual(x1, house["x_r"])
                self.assertTrue(low <= (top - floor) / metre <= high)
                self.assertLess(top, floor + house["storey_height"])
                self.assertAlmostEqual(piece.get_bottom()[1], floor, delta=0.03 * metre)

    def test_cross_ventilation_furniture_stays_below_the_air_paths_and_inside_the_room(self):
        case = CASES["crossRoom"]
        api = helpers(case["chapter"])
        self.assertAlmostEqual(api["CROSS_METRE"], case["metre"])
        self.assertAlmostEqual(api["CROSS_FLOOR_Y"], case["floorY"])
        for cast, x_m in api["CROSS_LIVING"]:
            with self.subTest(cast=cast):
                piece = VISUALS.furnish(cast, 1.0, 0.0, left=x_m)
                self.assertLessEqual(piece.get_right()[0], case["clearWidthM"])
                self.assertGreater(x_m, 0.0)
                self.assertLess(piece.get_top()[1], min(case["rowsM"]))
        living = sorted((VISUALS.furnish(cast, 1.0, 0.0, left=x_m) for cast, x_m in api["CROSS_LIVING"]), key=lambda piece: piece.get_left()[0])
        for a, b in zip(living, living[1:]):
            self.assertLess(a.get_right()[0], b.get_left()[0])
        self.assertEqual(list(api["CROSS_ROWS_M"]), case["rowsM"])
        self.assertLessEqual(case["seatedHeadM"] + 0.08, min(case["rowsM"]))

    def test_volume_people_room_stays_inside_the_safe_left_limit(self):
        case = CASES["volumeRoom"]
        text = (CHAPTERS / case["chapter"] / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn(f"ROOM_METRE = {case['metre']}", text)
        x = float(re.search(r"room_c = np\.array\(\[(-?[\d.]+),", text.split(f"class {case['beat']}")[1]).group(1))
        outer = x - (VISUALS.ROOM_CLEAR_M[0] / 2 + VISUALS.ROOM_WALL_M) * case["metre"]
        self.assertGreaterEqual(outer, VISUALS.SAFE_LEFT)

    def test_need_room_fills_the_free_band_inside_the_safe_limits(self):
        case = CASES["need_room"]
        text = (CHAPTERS / case["chapter"] / "🐍️.py").read_text(encoding="utf-8")
        x, y = (float(v) for v in re.search(r"room_c = np\.array\(\[(-?[\d.]+), (-?[\d.]+),", text).groups())
        np.testing.assert_allclose([x, y], case["center"][:2])
        k = case["metre"]
        left = x - (case["clear_m"][0] / 2 + case["wall_m"]) * k
        right = x + (case["clear_m"][0] / 2 + case["wall_m"]) * k
        top = y + case["clear_m"][1] / 2 * k + case["ceiling_m"] * k
        bottom = y - case["clear_m"][1] / 2 * k - case["floor_m"] * k
        self.assertGreaterEqual(left, VISUALS.SAFE_LEFT)
        self.assertLessEqual(top, VISUALS.SAFE_TOP)
        self.assertGreater(right - left, 5.5)
        self.assertGreaterEqual(bottom, VISUALS.SAFE_BOTTOM_FORMULA)

    def test_beats_use_the_lived_in_building_blocks(self):
        for chapter, needles in CASES["lifeLikeBeats"].items():
            text = (CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8")
            for needle in needles:
                with self.subTest(chapter=chapter, needle=needle):
                    self.assertIn(needle, text)

    def test_furnishing_casts_are_declared_in_the_staffage_manifest(self):
        manifest = json.loads((CHAPTERS.parents[1] / "🏗️authoring" / "🎨️visuals" / "🧍️staffage" / "🔣️.json").read_text(encoding="utf-8"))["casts"]
        for cast, expected in CASES["furnishing"]["casts"].items():
            self.assertEqual(manifest[cast]["asset"], expected["asset"])
            self.assertEqual(manifest[cast]["view"], "thermal")
            self.assertEqual(manifest[cast]["thermalSpanK"], 25)


class VentilationAdditions(unittest.TestCase):
    """🧩 Furnishing and ground added to the volume, natural, mechanical and house beats: pieces sit inside their rooms at catalog size, clear of text and air, and houses stand on a soil band without hatching."""

    @staticmethod
    def bounds(piece):
        points = np.array([[p[0], p[1]] for member in piece.family_members_with_points() for p in member.points])
        return points[:, 0].min(), points[:, 0].max(), points[:, 1].min(), points[:, 1].max()

    def test_volume_house_furniture_sits_on_both_floors_at_catalog_size_clear_of_the_formula_panel(self):
        case = CASES["additions"]["volume"]
        api = helpers(case["chapter"])
        model, scale, origin = api["_house_section"](), case["scale"], np.array(case["origin"], dtype=float)
        result = api["_furnish_pf_house"](model, origin, scale)
        sofa, worker, shelf, reader = (self.bounds(piece) for piece in result["pieces"])
        eg, og = origin[1] + model["slab"] * scale, origin[1] + model["pieces"]["decke"][2][1] * scale
        inner = (origin[0] + model["wall"] * scale, origin[0] + (model["w"] - model["wall"]) * scale)
        tol = case["tolerance"]
        for name, box, floor in (("sofa", sofa, eg), ("worker", worker, eg), ("shelf", shelf, og), ("reader", reader, og)):
            with self.subTest(piece=name):
                height, width = case["sizes"][name]
                self.assertAlmostEqual(box[2], floor, delta=tol)
                self.assertAlmostEqual(box[3] - box[2], height * scale, delta=tol)
                self.assertAlmostEqual(box[1] - box[0], width * scale, delta=tol)
                self.assertGreaterEqual(box[0], inner[0] - 1e-6)
                self.assertLessEqual(box[1], inner[1] + 1e-6)
                self.assertLess(box[1], case["panelX"] - case["panelGap"])
        self.assertLess(sofa[1], worker[0])
        self.assertLess(shelf[1], reader[0])
        self.assertLess(max(sofa[3], worker[3]), origin[1] + 3.0 * scale)

    def test_volume_ground_is_a_soil_band_with_horizontal_layer_lines_only(self):
        case = CASES["additions"]["volume"]
        api = helpers(case["chapter"])
        drawn = api["_pf_house"](api["_house_section"](), case["origin"], case["scale"])
        soil, layers = drawn["ground"][1]
        origin_y = case["origin"][1]
        self.assertAlmostEqual(soil.get_top()[1], origin_y, delta=1e-6)
        self.assertLess(soil.get_bottom()[1], origin_y)
        for line in layers:
            np.testing.assert_allclose(line.get_start()[1], line.get_end()[1])
            self.assertLess(line.get_start()[1], origin_y)
            self.assertGreater(line.get_start()[1], soil.get_bottom()[1])

    def test_natural_rooms_hold_a_standing_person_clear_of_clock_readout_and_cold_air(self):
        case = CASES["additions"]["natural2"]
        api = helpers(case["chapter"])
        k = case["units_per_m"]
        room = api["_vent_room"](case["origin_x"], case["floor_y"], k, "test", VISUALS.P_CYAN)
        self.assertIn(room["person"], room["group"].submobjects)
        x0, x1, y0, y1 = self.bounds(room["person"])
        self.assertAlmostEqual(y0, case["floor_y"], delta=case["tolerance"])
        low, high = case["personFraction"]
        self.assertTrue(low <= (y1 - y0) / (case["personHeightM"] * k) <= high)
        self.assertLess(y1, room["ceil"])
        self.assertGreater(x0, case["origin_x"] + 0.64 + case["clockHalfWidth"])
        source = (CHAPTERS / case["chapter"] / "🐍️.py").read_text(encoding="utf-8")
        reach = max(float(value) for value in re.findall(r"\binn\(r[sk], ([0-9.]+),", source))
        self.assertAlmostEqual(reach, case["coldAirEndFromInnerWall"])
        self.assertLess(x1, room["x_in"] - reach - case["gap"])
        sofa = self.bounds(room["sofa"])
        self.assertLess(sofa[1], x0)

    def test_night_icon_room_living_stays_above_the_fill_below_the_sill_and_clear_of_readout_and_sweep(self):
        case = CASES["additions"]["natural5"]
        api = helpers(case["chapter"])
        centre, width, height = np.array(case["center"]), case["width"], case["height"]
        metre = VISUALS.outline_metre(height)
        floor = VISUALS.outline_floor_y(centre[1], height)
        wall = VISUALS.ROOM_WALL_M * metre
        right = centre[0] + width / 2 - wall
        living = api["_icon_living"](metre, floor, right)
        sofa, reader = (self.bounds(piece) for piece in living)
        tol = case["tolerance"]
        self.assertGreater(living.z_index, 0)
        self.assertAlmostEqual(sofa[1], right, delta=tol)
        for box in (sofa, reader):
            self.assertAlmostEqual(box[2], floor, delta=tol)
            self.assertGreater(box[0], centre[0] - width / 2 + wall)
        self.assertLess(sofa[3], floor + case["windowSillM"] * metre)
        self.assertGreater(reader[0], centre[0] + case["readoutHalfWidth"])
        sweep = VISUALS.smooth_path([centre + np.array([-width / 2, case["sweepRise"], 0.0]), centre + np.array([0.0, case["sweepMid"], 0.0]),
                                     centre + np.array([width / 2, case["sweepRise"], 0.0])])
        samples = np.array([sweep.point_from_proportion(u) for u in np.linspace(0, 1, 200)])
        under = samples[(samples[:, 0] >= reader[0]) & (samples[:, 0] <= reader[1])]
        self.assertGreater(under[:, 1].min(), reader[3])

    def test_mechanical_comparison_rooms_hang_a_catalog_lamp_from_the_ceiling_clear_of_the_person(self):
        case = CASES["additions"]["mechanical3"]
        api = helpers(case["chapter"])
        metre = case["roomHeight"] / VISUALS.ROOM_CLEAR_M[1]
        for px, dx in zip(case["panelCenters"], case["lampOffsets"]):
            with self.subTest(panel=px):
                room = VISUALS.room_section(np.array([px + case["roomShift"], -0.85, 0.0]), w=case["roomWidth"], h=case["roomHeight"], wall=case["wall"], slab=case["wall"], window=(0.3, 0.75))
                x = px + case["roomShift"] + dx
                x0, x1, y0, y1 = self.bounds(api["_room_lamp"](room, case["roomHeight"], x))
                self.assertAlmostEqual(y1, room["y_c"], delta=case["tolerance"])
                self.assertAlmostEqual(y1 - y0, case["lampHeightM"] * metre, delta=case["tolerance"])
                self.assertAlmostEqual((x0 + x1) / 2, x, delta=case["tolerance"])
                self.assertGreater(x0, room["x_l"])
                self.assertLess(x1, room["x_r"])
                self.assertLess(x1, px + case["personX"] - case["personHalfWidthM"] * metre)
        source = (CHAPTERS / case["chapter"] / "🐍️.py").read_text(encoding="utf-8")
        for dx in case["lampOffsets"]:
            self.assertRegex(source, rf"bar\d, {re.escape(str(dx))}[,)]")

    def test_houses_stand_on_a_soil_band_wider_than_their_footprint(self):
        case = CASES["additions"]["ground"]
        api = helpers("🌡️heat-flow")
        for season, snow, tint in ((None, False, VISUALS.PASTEL_GREY), ("winter", True, VISUALS.PASTEL_GREY), ("summer", False, VISUALS.P_ORANGE)):
            with self.subTest(season=season):
                house = api["_house"](np.array(case["houseCenter"]), case["houseScale"], season=season)
                hs, ground = house["hs"], house["ground"]
                soil = ground[0]
                self.assertAlmostEqual(soil.get_top()[1], float(hs["floor"].get_bottom()[1]), delta=1e-6)
                self.assertLessEqual(soil.get_left()[0], hs["x_l"] - case["margin"])
                self.assertGreaterEqual(soil.get_right()[0], hs["x_r"] + case["margin"])
                self.assertEqual(len(ground.submobjects) > 3, snow)
                self.assertEqual(soil.get_fill_color().to_hex().lower(), tint.lower() if isinstance(tint, str) else tint.to_hex().lower())
        for chapter in ("🌡️heat-flow", *case["chapters"]):
            text = (CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8")
            with self.subTest(chapter=chapter):
                self.assertIn("house_ground(", text)
                self.assertRegex(text, r'FadeIn\((house\[|house_w\[|house_s\[)?"?ground')


    def test_text_exchange_never_shows_two_readings(self):
        case = CASES["additions"]["motion"]
        for progress, visible in case["fadeThroughTransform"]:
            with self.subTest(kind="transform", progress=progress):
                shown = Square(fill_opacity=1.0, stroke_opacity=1.0)
                exchange = VISUALS.fade_through(Transform(shown, Circle(fill_opacity=1.0, stroke_opacity=1.0), rate_func=linear))
                exchange.begin()
                exchange.interpolate_mobject(progress)
                self.assertAlmostEqual(shown.get_fill_opacity(), visible, delta=case["tolerance"])
        for progress, visible in case["fadeThroughNear"]["levels"]:
            with self.subTest(kind="near", progress=progress):
                shown = Square(fill_opacity=1.0, stroke_opacity=1.0)
                exchange = VISUALS.fade_through(Transform(shown, Circle(fill_opacity=1.0, stroke_opacity=1.0), rate_func=linear), near=case["fadeThroughNear"]["near"])
                exchange.begin()
                exchange.interpolate_mobject(progress)
                self.assertAlmostEqual(shown.get_fill_opacity(), visible, delta=case["tolerance"])
        for progress, old, new in case["fadeThroughExchange"]:
            with self.subTest(kind="exchange", progress=progress):
                stage = SimpleNamespace(out=Square(), into=Square())
                stage.interpolate_mobject = lambda alpha: (stage.out.set_fill(WHITE, opacity=1.0 - alpha), stage.into.set_fill(WHITE, opacity=alpha))
                VISUALS.fade_through(stage).interpolate_mobject(progress)
                self.assertAlmostEqual(stage.out.get_fill_opacity(), old, delta=case["tolerance"])
                self.assertAlmostEqual(stage.into.get_fill_opacity(), new, delta=case["tolerance"])
                self.assertEqual(min(stage.out.get_fill_opacity(), stage.into.get_fill_opacity()), 0.0)

    def test_caption_exchange_keeps_the_picture_moving(self):
        total = CASES["additions"]["motion"]["captionRunTime"]
        played, asked = [], []
        scene = SimpleNamespace(play=lambda *animations, run_time: played.append((animations, run_time)), renderer=SimpleNamespace(time=0.0), time=0.0)
        flow = object()
        old = VISUALS.caption_bar("Alt")
        new = VISUALS.carry_caption(scene, old, "Neu", lambda seconds: asked.append(seconds) or [flow])
        self.assertAlmostEqual(sum(run_time for _, run_time in played), total)
        self.assertEqual(asked, [run_time for _, run_time in played])
        self.assertTrue(all(flow in animations for animations, _ in played))
        self.assertIs(played[0][0][0].mobject, old)
        self.assertIs(played[1][0][0].mobject, new)

    def test_open_windows_use_the_projected_pose(self):
        case = CASES["additions"]["openWindows"]
        for chapter in case["chapters"]:
            with self.subTest(chapter=chapter):
                self.assertNotIn(case["unmovedPose"], (CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8"))
        window = VISUALS.window_glyph(0.0, 0.0, 1.4, depth=0.85 * 1.4, wall=case["windowWallM"], inward=1)
        closed, opened = window["sash"].get_right()[0], getattr(VISUALS, case["pose"])(window, fraction=case["fraction"]).get_right()[0]
        self.assertGreater(opened - closed, case["minProjectionM"])

    def test_limits_scene_opens_a_window_for_dust_and_noise(self):
        case = CASES["additions"]["limitsWindow"]
        source = (CHAPTERS / case["chapter"] / "🐍️.py").read_text(encoding="utf-8")
        scene = source[source.index("class Beat6_"):]
        self.assertIn(f'at(0, {case["sillM"]})[1]), float(at(0, {case["headM"]})[1])', scene)
        self.assertIn("at({}, {})".format(*case["dustFromM"]), scene)
        self.assertLess(case["sillM"], case["dustFromM"][1])
        self.assertLess(case["dustFromM"][1], case["headM"])
        self.assertLess(scene.index("_swap_sash(window.window"), scene.index("dust.animate"))


if __name__ == "__main__":
    unittest.main()
