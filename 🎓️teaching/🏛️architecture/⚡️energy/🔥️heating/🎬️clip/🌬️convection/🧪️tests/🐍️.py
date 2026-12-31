"""🧪 Winter ventilation scene: the furnished house, the breeze loops through the windows and the load behind them."""

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
CONVECTION = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.🌬️convection.🐍️")
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")


class WinterHouse(unittest.TestCase):
    def setUp(self):
        case = CASES["house"]
        self.house = VISUALS.house_section(np.array(case["center"]), case["scale"])
        self.furniture = VISUALS.furnish_house(self.house)
        low, high = self.house["windows"]
        storeys = ((low, self.house["y_f"], float(self.house["level_1"].get_bottom()[1])),
                   (high, float(self.house["level_1"].get_top()[1]), self.house["y_c"]))
        self.loops = [(w, floor, ceiling, CONVECTION._window_loop(w, floor, ceiling, self.house, reach, dy))
                      for w, floor, ceiling in storeys for reach, dy in ((1.0, 0.0), (0.82, 0.05))]

    def samples(self, path):
        return np.array([path.point_from_proportion(t)[:2] for t in np.linspace(0.0, 1.0, CASES["house"]["samples"])])

    def test_loops_enter_and_leave_through_the_window_on_the_left_wall(self):
        for window, _floor, _ceiling, path in self.loops:
            points = self.samples(path)
            self.assertLess(points[0][0], self.house["bottom_left"][0])
            self.assertLess(points[-1][0], self.house["bottom_left"][0])
            self.assertLess(points[0][1], points[-1][1])
            self.assertTrue(window["sill"] - 0.1 <= points[0][1] <= window["lintel"])
            self.assertTrue(window["sill"] <= points[-1][1] <= window["lintel"] + 0.2)

    def test_loops_stay_inside_their_storey_and_clear_of_the_furniture(self):
        clearance = CASES["house"]["furnitureClearance"]
        for _window, floor, ceiling, path in self.loops:
            inside = self.samples(path)
            inside = inside[inside[:, 0] > self.house["x_l"]]
            self.assertTrue(((inside[:, 1] >= floor - 1e-6) & (inside[:, 1] <= ceiling)).all())
            for x0, x1, top in self.furniture["boxes"]:
                blocked = (inside[:, 0] > x0 - clearance) & (inside[:, 0] < x1 + clearance) & (inside[:, 1] < top + clearance)
                if floor <= top:
                    self.assertFalse(blocked.any(), (x0, x1, top))

    def test_cold_air_sinks_to_the_floor_before_it_rises(self):
        for _window, floor, _ceiling, path in self.loops:
            points = self.samples(path)
            lowest = points[:, 1].argmin()
            self.assertLess(points[lowest][1] - floor, CASES["loop"]["floorClearance"])
            self.assertLess(lowest, len(points) * 0.6)

    def test_house_is_large_and_inside_the_free_band(self):
        case = CASES["house"]
        group = self.house["group"]
        self.assertLessEqual(group.get_top()[1], case["bandTop"])
        self.assertGreaterEqual(group.get_bottom()[1], case["bandBottom"] - 0.2)
        self.assertGreater(group.width, 4.2)

    def test_furniture_is_inside_the_walls(self):
        for x0, x1, _top in self.furniture["boxes"]:
            self.assertGreaterEqual(x0, self.house["x_l"])
            self.assertLessEqual(x1, self.house["x_r"])


class OpenWindow(unittest.TestCase):
    def test_sash_swings_into_the_room(self):
        case = CASES["window"]
        house = VISUALS.house_section(np.array(CASES["house"]["center"]), CASES["house"]["scale"])
        window = house["windows"][0]
        closed_far = max(v[0] for v in window["sash"][0].get_vertices())
        animation = CONVECTION._open_window(window)
        animation.begin()
        animation.interpolate(1.0)
        animation.finish()
        opened_far = max(v[0] for v in window["sash"][0].get_vertices())
        self.assertGreater(opened_far - closed_far, case["minimumSwingOverWall"] * window["wall"])
        goal = VISUALS.window_opening(window)
        np.testing.assert_allclose(window["sash"][0].get_vertices(), goal[0].get_vertices(), atol=1e-6)


    def test_closing_brings_the_sash_back_and_tilting_keeps_its_foot(self):
        house = VISUALS.house_section(np.array(CASES["house"]["center"]), CASES["house"]["scale"])
        window = house["windows"][0]
        closed = window["sash"][0].get_vertices().copy()
        for options in ({}, {"close": True}):
            animation = CONVECTION._open_window(window, **options)
            animation.begin()
            animation.interpolate(1.0)
            animation.finish()
        self.assertAlmostEqual(max(v[0] for v in window["sash"][0].get_vertices()), max(v[0] for v in closed), places=6)
        self.assertAlmostEqual(min(v[1] for v in window["sash"][0].get_vertices()), min(v[1] for v in closed), places=6)


class SceneLayout(unittest.TestCase):
    def test_scene_house_matches_the_tested_house(self):
        self.assertEqual(list(CONVECTION.HOUSE_AT), CASES["house"]["center"])
        self.assertEqual(CONVECTION.HOUSE_SCALE, CASES["house"]["scale"])

    def test_formula_panel_keeps_its_distance_to_ground_and_caption(self):
        case = CASES["layout"]
        house = VISUALS.house_section(np.array(CONVECTION.HOUSE_AT), CONVECTION.HOUSE_SCALE)
        _row, box, _items = CONVECTION.math_panel([("phi", r"\dot{Q}_{\mathrm{V}}", None), ("eq", "=", None), ("c", r"c_{\mathrm{Luft}}", None)],
                                                  size=CONVECTION.PANEL_SIZE, edge_buff=CONVECTION.PANEL_EDGE)
        soil = float(house["floor"].get_bottom()[1]) - case["soilDepth"]
        self.assertGreaterEqual(soil - float(box.get_top()[1]), case["minGap"])
        self.assertGreaterEqual(float(box.get_bottom()[1]) - case["captionTop"], case["minGap"])

    def test_factor_cards_share_one_grid_right_of_the_house(self):
        case = CASES["layout"]
        house = VISUALS.house_section(np.array(CONVECTION.HOUSE_AT), CONVECTION.HOUSE_SCALE)
        centres = CONVECTION.CARD_X + np.arange(3) * (CONVECTION.CARD_W + CONVECTION.CARD_GAP)
        self.assertGreater(centres[0] - CONVECTION.CARD_W / 2, house["eave_right"][0] + case["minGap"])
        self.assertLess(centres[-1] + CONVECTION.CARD_W / 2, case["frameRight"])


class HeatPaths(unittest.TestCase):
    def test_envelope_lanes_run_from_the_room_to_the_outside(self):
        house = VISUALS.house_section(np.array(CONVECTION.HOUSE_AT), CONVECTION.HOUSE_SCALE)
        outline = np.array([p[:2] for p in house["outer"]])

        def inside(point):
            x, y = point[:2]
            crossings = 0
            for (x0, y0), (x1, y1) in zip(outline, np.roll(outline, -1, axis=0)):
                if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
                    crossings += 1
            return crossings % 2 == 1

        lanes = CONVECTION._envelope_lanes(house)
        self.assertEqual(len(lanes), CASES["envelope"]["lanes"])
        for lane in lanes:
            self.assertTrue(inside(lane.get_start()))
            self.assertFalse(inside(lane.get_end()))

    def test_ground_floor_air_of_the_unit_ends_above_the_heat_loss_arrow(self):
        """Language-agnostic: the air paths of the ventilation unit end at the opening of the ground-floor ducts, clear of the transmission arrow below."""
        house = CONVECTION.house_section(np.array(CONVECTION.HOUSE_AT), scale=CONVECTION.HOUSE_SCALE)
        unit, arrow = CONVECTION._house_unit(house), CONVECTION._envelope_lanes(house)[0]
        opening = float(unit["group"].get_bottom()[1])
        for path in (*unit["warm"], *unit["cold"]):
            self.assertGreaterEqual(float(path.get_bottom()[1]), opening - 1e-6)
        self.assertGreaterEqual(opening - float(arrow.get_center()[1]), CASES["unitAirGap"])

    def test_supply_air_temperature_follows_the_recovery(self):
        case = CASES["recovery"]
        expected = np.interp(case["eta"], [0.0, 1.0], [case["outdoorC"], case["indoorC"]])
        np.testing.assert_allclose([CONVECTION._supply_temperature(e) for e in case["eta"]], expected)


class VentilationLoad(unittest.TestCase):
    def test_load_equals_volume_flow_heat_capacity_and_temperature_difference(self):
        case = CASES["stack"]
        load = float(np.prod([case["vDotM3h"], case["cWhM3K"], case["dTheta"]]))
        self.assertAlmostEqual(load, case["loadW"], delta=case["toleranceW"])
        self.assertAlmostEqual(CONVECTION.Q_V_W, case["loadW"], delta=60.0)


if __name__ == "__main__":
    unittest.main()
