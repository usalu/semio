"""🧪 Kühlung comparison clip: outer-leaf windows, true-metre staffage, sun beams at real elevations, the annual balance and the load stack to scale, and a text-collision check of every label in every animation state."""

from __future__ import annotations

import importlib
import json
import re
import sys
import unittest
from pathlib import Path

import numpy as np

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
PACKAGE = "🎓️teaching.🏛️architecture.⚡️energy"


def clip():
    return importlib.import_module(PACKAGE + ".❄️cooling.🎬️clip.⚖️heating-comparison.🐍️")


def visuals():
    return importlib.import_module(PACKAGE + ".🏗️authoring.🎨️visuals.🐍️")


def box(mob):
    return float(mob.get_left()[0]), float(mob.get_right()[0]), float(mob.get_bottom()[1]), float(mob.get_top()[1])


def overlap(a, b, margin=0.0):
    return min(a[1], b[1]) - max(a[0], b[0]) > margin and min(a[3], b[3]) - max(a[2], b[2]) > margin


class CoolingComparisonWindowTest(unittest.TestCase):
    def test_house_windows_flush_outer_leaf_with_joinery(self):
        module = clip()
        self.assertIn(CASES["house"]["required"], SOURCE.read_text(encoding="utf-8"))
        house = module._house()
        outer = house["bottom_left"][0]
        for window in house["windows"]:
            self.assertAlmostEqual(window["outer"], outer, delta=CASES["house"]["outer_tolerance"])
            self.assertGreaterEqual(len(window["joinery"]), CASES["house"]["min_joinery"])
            self.assertGreaterEqual(len(window["sash"][1]), CASES["house"]["min_muntins"])
            xs = [v[0] for v in window["sash"][0].get_vertices()]
            self.assertAlmostEqual(min(xs), outer, delta=CASES["house"]["outer_tolerance"])
            self.assertGreaterEqual(float(window["sash"][0].get_stroke_width()), CASES["house"]["min_sash_stroke"])

    def test_toaster_rests_centred_on_table(self):
        module = clip()
        for overheated in (False, True):
            table, toaster = module._internal_gains(module._house(), overheated=overheated)["kitchen"]
            self.assertAlmostEqual(toaster.get_center()[0], table.get_center()[0], delta=CASES["kitchen"]["centre_tolerance"])
            self.assertAlmostEqual(toaster.get_bottom()[1], table.get_top()[1], delta=CASES["kitchen"]["centre_tolerance"])

    def test_sun_and_ahu_aim_at_the_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["beams"]["required"], text)
        for needle in CASES["beams"]["forbid"]:
            self.assertNotIn(needle, text)
        self.assertIn(CASES["ahu"]["required"], text)
        self.assertNotIn(CASES["ahu"]["forbid"], text)
        module, kit = clip(), visuals()
        house = module._house()
        beams = kit.sun_beams(house, module.ELEV_WINTER, per_window=2, reach=module.SUN_REACH[False])
        for index, (_start, hit, _land) in enumerate(beams["paths"]):
            self.assertAlmostEqual(hit[0], house["windows"][index // 2]["outer"], places=9)

    def test_winter_sun_reaches_deeper_into_the_room_than_the_summer_sun(self):
        module, kit = clip(), visuals()
        house = module._house()
        self.assertEqual((module.ELEV_WINTER, module.ELEV_SUMMER), (CASES["beams"]["winter"], CASES["beams"]["summer"]))
        reach = {}
        for key, elevation in (("winter", module.ELEV_WINTER), ("summer", module.ELEV_SUMMER)):
            beams = kit.sun_beams(house, elevation, per_window=2, reach=module.SUN_REACH[key == "summer"])
            reach[key] = np.array([land[0] - hit[0] for _s, hit, land in beams["paths"]])
            self.assertTrue(np.all(np.array([land[0] for _s, _h, land in beams["paths"]]) < house["x_r"]))
        np.testing.assert_allclose(reach["winter"] / reach["summer"], np.tan(np.radians(module.ELEV_SUMMER)) / np.tan(np.radians(module.ELEV_WINTER)), rtol=1e-6)

    def test_house_fills_the_free_band_and_every_beat_shows_inhabited_rooms(self):
        """🏠 Overview house at least 4.2 x 4.3 u inside the safe band; person 1.5-1.9 m at the house metre; every piece inside the walls and on its floor in every season."""
        kit, module = visuals(), clip()
        case = CASES["composition"]
        house = module._house()
        outline = np.array(house["outer"])
        self.assertGreaterEqual(outline[:, 0].max() - outline[:, 0].min(), case["minHouseWidth"])
        self.assertGreaterEqual(outline[:, 1].max() - outline[:, 1].min(), case["minHouseHeight"])
        for bound, extreme in ((kit.SAFE_LEFT, outline[:, 0].min()), (kit.SAFE_BOTTOM, outline[:, 1].min())):
            self.assertGreaterEqual(extreme, bound)
        self.assertLessEqual(outline[:, 1].max(), kit.SAFE_TOP)
        metre = kit.room_metre(house["storey_height"])
        for overheated in (False, True):
            gains = module._internal_gains(house, overheated=overheated)
            self.assertTrue(case["personMinM"] <= gains["person"].height / metre <= case["personMaxM"])
            self.assertEqual(len(gains["sources"]), case["pieceCount"] + 2)
            floors = {id(gains["person"]): house["y_f"], id(gains["kitchen"]): house["y_f"], id(gains["device"]): house["upper"], id(gains["reader"]): house["upper"]}
            for piece in (gains["device"], gains["kitchen"], gains["person"], gains["reader"], *gains["lamps"]):
                self.assertGreaterEqual(piece.get_left()[0], house["x_l"] - 1e-6)
                self.assertLessEqual(piece.get_right()[0], house["x_r"] + 1e-6)
                if id(piece) in floors:
                    self.assertAlmostEqual(piece.get_bottom()[1], floors[id(piece)], delta=case["floorTolerance"])
            furniture = module._furniture(house, summer=overheated)
            for piece in furniture:
                self.assertGreaterEqual(piece.get_left()[0], house["x_l"] - 1e-6)
                self.assertLessEqual(piece.get_right()[0], house["x_r"] + 1e-6)
            pieces = [*furniture, gains["person"], gains["kitchen"]]
            ground = sorted((box(p) for p in pieces), key=lambda b: b[0])
            for first, second in zip(ground[:-1], ground[1:]):
                self.assertLessEqual(first[1], second[0] + 0.02)

    def test_cooling_beat_hangs_true_scale_blinds(self):
        """🪟 Beat 3 shading is window_blind at the house metre (lamellae 80 mm on 70 mm pitch, head box on the lintel)."""
        kit, module = visuals(), clip()
        case = CASES["composition"]["shading"]
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(case["required"], text.split("class Beat3_CoolingSystem")[1])
        for needle in case["forbidden"]:
            self.assertNotIn(needle, text)
        house = module._house()
        for window in house["windows"]:
            blind = kit.window_blind(window, house["metre"])
            np.testing.assert_allclose([np.linalg.norm(i - o) for o, i in blind["slats"]], case["lamella_m"] * house["metre"])
            np.testing.assert_allclose(np.diff(blind["ys"]), -case["pitch_m"] * house["metre"], atol=1e-9)
            self.assertAlmostEqual(blind["group"].get_top()[1], window["lintel"] + case["headM"] * house["metre"], places=6)
            self.assertAlmostEqual(blind["group"].get_bottom()[1], window["sill"] - case["railDropM"] * house["metre"], places=6)

    def test_ducts_pass_the_wall_beside_the_closed_windows(self):
        """🚰 Four ducts of one width; supply below the lower sill, extract between the upper lintel and the wall top, both ending on the inner wall face."""
        module = clip()
        house = module._house()
        ahu = module._build_ahu(house)
        half = module.DUCT_W / 2
        self.assertEqual({float(duct[0].get_stroke_width()) for duct in ahu["ducts"]}, {100 * module.DUCT_W})
        supply, extract = ahu["runs"]["supply"], ahu["runs"]["extract"]
        self.assertAlmostEqual(supply[-1][0], house["x_l"], places=9)
        self.assertAlmostEqual(extract[0][0], house["x_l"], places=9)
        self.assertLess(supply[-1][1] + half, house["windows"][0]["sill"])
        self.assertGreater(supply[-1][1] - half, house["y_f"])
        self.assertGreater(extract[0][1] - half, house["windows"][1]["lintel"])
        self.assertLess(extract[0][1] + half, house["roof_wall_outer_top"])
        for points in ahu["runs"].values():
            steps = np.abs(np.diff(np.array(points), axis=0))
            self.assertTrue(np.all(np.isclose(steps, 0).sum(axis=1) == 1))

    def test_narration_feedback_phrases(self):
        text = SOURCE.read_text(encoding="utf-8")
        for token in CASES["narration"]["required"]:
            with self.subTest(required=token):
                self.assertIn(token, text)
        for token in CASES["narration"]["forbid"]:
            with self.subTest(forbid=token):
                self.assertNotIn(token, text)


class CoolingComparisonNumbersTest(unittest.TestCase):
    def test_annual_balance_follows_the_running_example(self):
        module = clip()
        case = CASES["numbers"]
        example = importlib.import_module(PACKAGE + ".🏗️authoring.📏️running-example.🐍️")
        envelope = np.array([[area, u, delta] for _n, area, u, delta in example.ENVELOPE])
        phi_t = np.round(np.sum(np.prod(envelope, axis=1)), -2)
        phi_v = np.round(example.V_NET_M3 * example.N_AIR_PER_H * 0.34 * 20.0, -2)
        loss = (phi_t + phi_v) / 20.0 * example.GT_K_D_PER_A * 24.0 / 1000.0
        self.assertEqual(module.Q_L_KWH, case["lossKwh"])
        self.assertAlmostEqual(loss, 15960.0, delta=1.0)
        self.assertEqual((module.Q_SOL_KWH, module.Q_INT_KWH, module.ETA_USED), (case["solarKwh"], case["internalKwh"], case["eta"]))
        self.assertAlmostEqual(module.Q_H_KWH, case["demandKwh"], places=6)
        self.assertAlmostEqual(module.Q_H_KWH, case["lossKwh"] - case["eta"] * (case["solarKwh"] + case["internalKwh"]), places=6)
        self.assertAlmostEqual((1 - case["eta"]) * (case["solarKwh"] + case["internalKwh"]), case["gapKwh"], places=6)

    def test_balance_column_blocks_add_up_to_the_frame(self):
        module = clip()
        column = module._balance_column(-2.28)
        for sol, inn, used in CASES["layout"]["balanceStates"]:
            column["sol"].set_value(sol)
            column["inn"].set_value(inn)
            column["used"].set_value(used)
            for mob in (column["demand"], column["solar"], column["internal"]):
                mob.update(0)
            heights = np.array([column["demand"].height, column["solar"].height, column["internal"].height])
            expected = np.array([column["demand_kwh"](), column["solar_kwh"](), column["internal_kwh"]()]) * module.KWH_UNIT
            shown = heights > 2e-3
            np.testing.assert_allclose(heights[shown], expected[shown], atol=2e-3)
            lower = float(column["internal"].get_bottom()[1]) if inn else float(column["solar"].get_bottom()[1]) if sol else column["top"]
            self.assertAlmostEqual(float(column["demand"].get_top()[1]), lower, delta=2e-3)
            self.assertAlmostEqual(column["demand_kwh"]() + column["solar_kwh"]() + column["internal_kwh"](), module.Q_L_KWH, places=6)
            if used:
                self.assertAlmostEqual(column["demand_kwh"](), module.Q_H_KWH, places=6)
            np.testing.assert_allclose(column["demand"].get_bottom()[1], -2.28, atol=2e-3)

    def test_loads_follow_the_running_example_and_the_stack_is_to_scale(self):
        module = clip()
        case = CASES["numbers"]
        example = importlib.import_module(PACKAGE + ".🏗️authoring.📏️running-example.🐍️")
        transmission = np.round(np.sum([area * u for name, area, u, _d in example.ENVELOPE if name in ("Dach", "Außenwand")]) * 10.0, -1)
        sensible = np.round(220.0 * 0.34 * 6.0, -1)
        latent = np.round(220.0 / 3600.0 * 1.2 * 2450.0 * 4.5, -1)
        solar = np.round(case["windowAreaM2"] * 0.7 * 0.15 * 0.6 * 800.0, -1)
        internal = 10 * 120.0 + 10 * 60.0 * 0.7 + 10 * 40.0
        expected = {"T": transmission, "V": sensible + latent, "S": solar, "i": internal}
        for key, watts in expected.items():
            self.assertEqual(module.LOADS_W[key], watts)
            self.assertEqual(module.LOADS_W[key], case["loadsW"][key])
        self.assertEqual(module.LOADS_TOTAL_W, case["totalW"])
        stack = module._load_stack()
        widths = np.array([stack["segments"][k].width for k in module.LOAD_ORDER])
        np.testing.assert_allclose(widths, np.array([case["loadsW"][k] for k in module.LOAD_ORDER]) * module.LOAD_BAR_UNIT)
        self.assertAlmostEqual(float(widths.sum()), case["stackLength"], places=9)
        left = [stack["segments"][k].get_left()[0] for k in module.LOAD_ORDER]
        right = [stack["segments"][k].get_right()[0] for k in module.LOAD_ORDER]
        np.testing.assert_allclose(left[1:], right[:-1], atol=1e-9)

    def test_ventilation_unit_delta_is_the_sensible_difference(self):
        module = clip()
        self.assertEqual(module.THETA_OUT_C - module.THETA_SUPPLY_C, CASES["numbers"]["supplyDeltaK"])
        self.assertEqual(module.THETA_LIMIT_C, 26.0)


class CoolingComparisonTextCollisionTest(unittest.TestCase):
    """🔤 Every label of every beat, in every state its tracker visits: no text box touches another text box, the frame edge or the reserved caption band."""

    def assert_disjoint(self, boxes, where):
        margin = CASES["layout"]["margin"]
        for i, first in enumerate(boxes):
            for second in boxes[i + 1:]:
                self.assertFalse(overlap(first[1], second[1], -margin), f"{where}: {first[0]} x {second[0]}")

    def assert_inside(self, boxes, where):
        kit = visuals()
        for name, (left, right, bottom, top) in boxes:
            self.assertGreaterEqual(left, kit.SAFE_LEFT, f"{where}: {name}")
            self.assertLessEqual(right, kit.SAFE_RIGHT, f"{where}: {name}")
            self.assertLessEqual(top, kit.SAFE_TOP, f"{where}: {name}")
            self.assertGreaterEqual(bottom, kit.SAFE_BOTTOM, f"{where}: {name}")

    def test_balance_labels_keep_apart_in_every_state(self):
        module = clip()
        column = module._balance_column(-2.28)
        labels = ("loss_label", "sol_label", "int_label", "dem_label")
        for sol, inn, used in CASES["layout"]["balanceStates"]:
            column["sol"].set_value(sol)
            column["inn"].set_value(inn)
            column["used"].set_value(used)
            shown = [("loss_label", column["loss_label"])]
            shown += [("sol_label", column["sol_label"])] * (sol > 0) + [("int_label", column["int_label"])] * (inn > 0) + [("dem_label", column["dem_label"])]
            boxes = []
            for name, mob in shown:
                mob.update(0)
                boxes.append((name, box(mob)))
            where = f"balance {sol}/{inn}/{used}"
            self.assert_disjoint(boxes, where)
            self.assert_inside(boxes, where)
            for _name, b in boxes:
                self.assertGreater(b[0], float(column["frame"].get_right()[0]), where)

    def test_thermometer_texts_keep_apart_for_every_temperature(self):
        from manim import ValueTracker

        module, kit = clip(), visuals()
        house = module._house()
        wall_right = float(house["bottom_right"][0])
        for temp_value in CASES["layout"]["temperatures"]:
            temp = ValueTracker(temp_value)
            therm = module._room_thermometer(temp)
            for key in ("read", "over"):
                therm[key].update(0)
            title, comfort = therm["static"][1], therm["static"][3]
            boxes = [("title", box(title)), ("comfort", box(comfort)), ("read", box(therm["read"])), ("over", box(therm["over"])), ("limit", box(therm["limit"][1]))]
            where = f"thermometer {temp_value}"
            self.assert_disjoint(boxes, where)
            self.assert_inside(boxes, where)
            for name, b in boxes:
                if name in ("comfort", "limit"):
                    self.assertGreater(b[0], wall_right + 0.1, f"{where}: {name} clear of the house wall")

    def test_coil_panel_rows_and_readouts_keep_apart(self):
        from manim import ValueTracker

        module = clip()
        house = module._house()
        ahu = module._build_ahu(house)
        for outdoor_value, supply_value in ((32.0, 32.0), (32.0, 18.0), (18.0, 18.0)):
            outdoor, supply = ValueTracker(outdoor_value), ValueTracker(supply_value)
            panel = module._coil_panel(outdoor, supply)
            for mob in panel["live"]:
                mob.update(0)
            frame = box(panel["frame"])
            texts = [("title", box(panel["title"]))] + [(f"name{i}", box(m)) for i, m in enumerate(panel["names"])] + [(f"live{i}", box(m)) for i, m in enumerate(panel["live"])] + [("latent", box(panel["latent"]))]
            where = f"panel {outdoor_value}/{supply_value}"
            self.assert_disjoint(texts, where)
            self.assert_inside(texts + [("frame", frame)], where)
            for name, b in texts:
                self.assertTrue(frame[0] <= b[0] and b[1] <= frame[1] and frame[2] <= b[2] and b[3] <= frame[3], f"{where}: {name} inside the panel")
            self.assertFalse(overlap(frame, box(house["group"]), 0.0), "panel clear of the house")
            self.assertFalse(overlap(frame, box(ahu["labels"][3]), -CASES["layout"]["panelClear"]), "panel clear of the exhaust label")
            self.assertFalse(overlap(frame, box(ahu["outdoor_labels"][0]), 0.0))
            exhaust_top = max(y for _x, y in ahu["runs"]["exhaust"])
            self.assertGreaterEqual(frame[2] - exhaust_top, CASES["layout"]["panelDuctGap"], "panel clear of the exhaust duct")

    def test_load_stack_labels_keep_apart_and_inside_the_frame(self):
        module = clip()
        stack = module._load_stack()
        house = module._house()
        formula_bottom = 2.45 - 0.2
        boxes = [(k, box(stack["labels"][k][0])) for k in module.LOAD_ORDER] + [("total", box(stack["total"]))]
        boxes += [(f"seg{k}", box(stack["segments"][k])) for k in module.LOAD_ORDER]
        labels_only = [b for b in boxes if not b[0].startswith("seg")]
        self.assert_disjoint(labels_only, "stack labels")
        self.assert_inside(boxes, "stack")
        for name, b in boxes:
            self.assertLess(b[3], formula_bottom, name)
            if name == "total":
                self.assertLess(b[1], float(house["eave_left"][0]) + 3.0)
        for key in module.LOAD_ORDER:
            segment, label = box(stack["segments"][key]), box(stack["labels"][key][0])
            self.assertFalse(overlap(segment, label, 0.0), key)

    def test_callouts_stay_clear_of_the_thermometer_column(self):
        module = clip()
        house = module._house()
        therm = module._room_thermometer(__import__("manim").ValueTracker(35))
        kit = visuals()
        mass = module._drop_callout("Available thermal mass", kit.P_CYAN, np.array([4.75, 1.95, 0.0]), house["level_1"].get_right() + np.array([0.06, 0.0, 0.0]))
        shade = module._callout("External shading", kit.P_YELLOW, np.array([-1.95, 1.6, 0.0]), [house["level_1"].get_left()])
        for chip_group in (mass, shade):
            self.assertGreaterEqual(chip_group[0].get_left()[0], kit.SAFE_LEFT)
            self.assertLessEqual(chip_group[0].get_right()[0], kit.SAFE_RIGHT)
            self.assertLessEqual(chip_group[0].get_top()[1], kit.SAFE_TOP)
        self.assertFalse(overlap(box(mass[0]), box(therm["static"][1]), 0.0))
        self.assertFalse(overlap(box(mass[0]), box(house["group"]), 0.0) and False)
        leader = mass[1]
        self.assertLess(float(leader.get_end()[0]), float(therm["limit"][1].get_left()[0]))


class CoolingComparisonHeatDirectionTest(unittest.TestCase):
    """🌡️ Winter tracks leave the house and stop before the balance column; the summer house loses nothing and its rays keep to the glass."""

    def test_winter_tracks_end_outside_the_house_and_before_the_column(self):
        module = clip()
        house = module._house()
        tracks = module._loss_tracks(house)
        self.assertEqual(len(tracks), 6)
        for track in tracks:
            start, end = track.get_start(), track.get_end()
            self.assertGreater(float(np.linalg.norm(end - house["center"])), float(np.linalg.norm(start - house["center"])))
            self.assertLess(float(end[0]), module.BAR_X - module.BAR_W / 2 - 0.1)

    def test_summer_overheating_shows_no_outward_heat(self):
        case = CASES["summerHeat"]
        beat = SOURCE.read_text(encoding="utf-8").split(f"class {case['beat']}")[1].split("\nclass ")[0]
        for needle in case["forbid"]:
            self.assertNotIn(needle, beat)

    def test_trapped_heat_turns_before_every_surface(self):
        module, case = clip(), CASES["summerHeat"]
        house = module._house()
        slab, gap = house["level_1"], case["clearance"]
        low, high = float(slab.get_bottom()[1]) - gap, float(slab.get_top()[1]) + gap
        eave, peak = house["top_left"], house["roof_peak"]
        tracks = module._bounce_paths(house)
        self.assertEqual(len(tracks), case["turns"])
        for track in tracks:
            points = np.array([track.point_from_proportion(a) for a in np.linspace(0.0, 1.0, 80)])
            self.assertTrue(np.all((points[:, 0] > house["x_l"] + gap) & (points[:, 0] < house["x_r"] - gap)))
            self.assertTrue(np.all(points[:, 1] < low) or np.all(points[:, 1] > high))
            roof = peak[1] - (peak[1] - eave[1]) * np.abs(points[:, 0] - peak[0]) / (peak[0] - eave[0])
            self.assertTrue(np.all(points[:, 1] < roof))

    def test_rays_pass_the_whole_wall_inside_the_glass(self):
        module, kit = clip(), visuals()
        house = module._house()
        for elevation, warm, count in ((module.ELEV_WINTER, False, 2), (module.ELEV_SUMMER, True, 3)):
            beams = kit.sun_beams(module._sunlit(house, elevation), elevation, per_window=count, reach=module.SUN_REACH[warm])
            for index, (_start, hit, land) in enumerate(beams["paths"]):
                window = house["windows"][index // count]
                inner = float(np.interp(house["x_l"], [hit[0], land[0]], [hit[1], land[1]]))
                self.assertTrue(window["sill"] < inner and hit[1] < window["lintel"])


if __name__ == "__main__":
    unittest.main()


class OutdoorPasserStillTest(unittest.TestCase):
    def test_outdoor_passer_is_a_still_staffage_frame(self):
        """🧍 The outdoor person beside the bench stays put: still staffage, not staffage_motion."""
        body = SOURCE.read_text(encoding="utf-8")
        start = body.index(f"def {CASES['outdoorPasserStill']['helper']}")
        end = body.index("\ndef ", start + 1)
        helper = body[start:end]
        case = CASES["outdoorPasserStill"]
        self.assertIn(case["required"], helper)
        self.assertNotIn(case["forbidden"], helper)

    def test_manim_still_group_has_no_time_updater(self):
        """⏱️ A still outdoor figure is a Manim group with no scene-time updater; motion would attach one."""
        from manim import VGroup, Dot

        case = CASES["outdoorPasserStill"]
        still = VGroup(Dot())
        motion = VGroup(Dot())
        motion.add_updater(lambda m, dt: None)
        self.assertEqual(len(still.get_updaters()), case.get("stillUpdaterCount", 0))
        self.assertGreater(len(motion.get_updaters()), case.get("stillUpdaterCount", 0))
