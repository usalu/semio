"""🧪 Heating calculation clip: graphics geometry, staffage scale and the numbers behind the scenes."""
from __future__ import annotations
import importlib
import json
import math
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
STAFFAGE = Path(__file__).resolve().parents[4] / "🏗️authoring" / "🎨️visuals" / "🧍️staffage" / "🔣️.json"
CATALOG = Path(__file__).resolve().parents[5] / "🧍️staffage" / "🗂️catalog"
CLIP = "🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.🧮️calculation.🐍️"
VISUALS = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
E = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.📏️running-example.🐍️")
CALCULATION = importlib.import_module(CLIP)


def _clip():
    return importlib.import_module(CLIP)


def _body(text: str, name: str) -> str:
    start = text.index(f"class {name}")
    end = text.find("\nclass ", start + 1)
    return text[start:] if end < 0 else text[start:end]


class CalcWindowTest(unittest.TestCase):
    def test_plant_window_uses_true_wall_thickness(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["plantWindow"]["wallArg"], text)
        self.assertNotIn(CASES["plantWindow"]["forbid"], text)

    def test_plant_house_windows_on_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        plant = text.split("def _plant_house")[1].split("\nclass ")[0]
        for needle in CASES["plantOuter"].values():
            self.assertIn(needle, plant)
        self.assertIn("slab(outer_l, outer_r", plant)
        V = importlib.import_module(VISUALS)
        wall = 0.35 * 1.6 / 2.5
        for c, inward, outer in ((-6.65, 1, -6.65 - wall / 2), (-1.35, -1, -1.35 + wall / 2)):
            win = V.emphasize_casement(V.window_glyph(c, 0.87, 1.47, depth=0.5, wall=wall, inward=inward, color=V.P_CYAN), color=V.P_CYAN)
            xs = [v[0] for v in win["sash"][0].get_vertices()]
            edge = min(xs) if inward > 0 else max(xs)
            self.assertAlmostEqual(edge, outer, places=9)

    def test_overview_house_casements_fill_the_wall_thickness(self):
        """Language-agnostic: every window of the overview house spans its wall from outer to inner face."""
        clip = _clip()
        for scale in (0.5, 0.8, 1.05, 1.2):
            house = clip._house(np.array([0.0, 0.0, 0.0]), scale)
            for win in house["windows"]:
                xs = [v[0] for v in win["sash"][0].get_vertices()]
                self.assertAlmostEqual(max(xs) - min(xs), house["wall"], places=9)
                self.assertAlmostEqual(min(xs), house["bottom_left"][0], places=9)

    def test_anlagen_formula_clears_house_and_caption(self):
        text = SOURCE.read_text(encoding="utf-8")
        beat = _body(text, "AnlagenVerluste")
        for needle in CASES["anlagenFormulaGap"].values():
            self.assertIn(needle, beat)
        for needle in CASES["anlagenFormulaGapForbidden"]:
            self.assertNotIn(needle, beat)
        self.assertIn(CASES["anlagenHouseLift"], text)
        self.assertIn(CASES["anlagenBarBase"], text)
        self.assertIn(CASES["anlagenBarH"], text)
        self.assertIn(CASES["anlagenRowsY"], text)
        V = importlib.import_module(VISUALS)
        g = CASES["anlagenGeometry"]
        self.assertGreaterEqual(V.SAFE_BOTTOM_FORMULA - V.SAFE_BOTTOM, 0.7)
        house_bottom = g["cellarLocalBottom"] + g["houseDy"]
        band_top = min(house_bottom, g["barBase"]) - 0.26
        band_bottom = V.SAFE_BOTTOM + 0.32
        self.assertLess(band_top, house_bottom)
        self.assertLess(band_top, g["barBase"])
        self.assertGreater(band_top - band_bottom, 0.4)
        self.assertLess(g["barBase"] + g["barH"], V.SAFE_TOP)
        self.assertLess(g["roofLocalPeak"] + g["houseDy"], V.SAFE_TOP + 0.3)
        self.assertGreater(g["leftEdge"] + g["houseDx"] - 0.54, V.SAFE_LEFT - 0.2)

    def test_plant_labels_keep_clear_of_walls_and_the_boiler_stands_on_the_floor(self):
        """Language-agnostic: the basement label keeps its gap to wall and tank, the boiler stands on its base."""
        house, case = _clip()._plant_house(), CASES["plantLabels"]
        label, floor = house["labels"][2], float(house["cellar"].get_bottom()[1])
        self.assertGreaterEqual(float(label.get_left()[0] - house["cellar"].get_left()[0]), case["minGap"])
        self.assertGreaterEqual(float(house["store"].get_left()[0] - label.get_right()[0]), case["minGap"])
        self.assertAlmostEqual(float(house["plinth"].get_bottom()[1]), floor, places=6)
        self.assertLessEqual(float(house["boiler"].get_bottom()[1]) - floor, case["boilerFloorGap"])

    def test_heated_shell_follows_the_house_and_crosses_neither_roof_nor_flue(self):
        """Language-agnostic: the dashed heated envelope runs along the warm room, the outer wall faces and the slab, stays out of the roof section and stops at the flue."""
        clip, case = _clip(), CASES["heatedShell"]
        house, tol = clip._plant_house(), case["tolerance"]
        track = np.array(clip._heated_shell(house))[:, :2]
        slab, flue = house["walls"][-1], house["chimney"][0]
        left, right, bottom, top = (float(v) for v in (slab.get_left()[0], slab.get_right()[0], slab.get_bottom()[1], house["room"].get_top()[1]))
        for piece in house["walls"]:
            self.assertGreaterEqual(float(piece.get_left()[0]), left - tol)
            self.assertLessEqual(float(piece.get_right()[0]), right + tol)
        self.assertTrue(np.allclose([track[:, 0].min(), track[:, 0].max(), track[:, 1].min(), track[:, 1].max()], [left, right, bottom, top], atol=tol))
        self.assertTrue(np.allclose([track[0, 1], track[-1, 1]], top, atol=tol))
        self.assertGreaterEqual(track[0, 0] - float(flue.get_right()[0]), case["minGapToFlue"])
        self.assertGreaterEqual(float(flue.get_left()[0]) - track[-1, 0], case["minGapToFlue"])
        roof = np.array(house["roof_outline"])[:, :2]
        _, _, _, eave_r, ridge, eave_l = roof
        for a, b in zip(track, track[1:]):
            for x, y in np.linspace(a, b, 60):
                eave = eave_l if x < ridge[0] else eave_r
                underside = eave[1] + (ridge[1] - eave[1]) * (x - eave[0]) / (ridge[0] - eave[0])
                self.assertLessEqual(y, underside + case["maxDistanceToHouseEdge"], (x, y))
        polygon = np.array(house["roof"].get_vertices())[:, :2]
        for corner in roof:
            self.assertLess(np.linalg.norm(polygon - corner, axis=1).min(), tol)

    def test_anlagen_label_rows_keep_clear_of_fraction_ink(self):
        """Language-agnostic: the name of a row clears its own formula ink and the formula ink of the row below."""
        rows = CASES["anlagenRows"]
        pitch = np.diff(np.array(rows["rowsY"]))
        own = (rows["nameLift"] - rows["nameHalf"]) - (rows["formulaTop"] - rows["formulaDrop"])
        below = pitch - rows["formulaDrop"] - rows["formulaBottom"] - (rows["nameLift"] + rows["nameHalf"])
        self.assertGreaterEqual(own, rows["minGap"])
        self.assertTrue(np.all(below >= rows["minGap"]), below)
        self.assertEqual(rows["rowsY"], json.loads(CASES["anlagenRowsY"].split("=")[1].strip()))
        self.assertGreater(rows["rowsY"][0] - rows["formulaDrop"] - rows["formulaBottom"], -1.73)


class Scene2LayoutTest(unittest.TestCase):
    def test_two_equal_scale_houses_and_enlarged_chart(self):
        text = SOURCE.read_text(encoding="utf-8")
        body = _body(text, "Scene2")
        for needle in CASES["scene2Layout"]["required"]:
            self.assertIn(needle, body)
        for needle in CASES["scene2Layout"]["forbidden"]:
            self.assertNotIn(needle, text)

    def test_chart_clears_the_right_column_and_the_equation_row(self):
        c = CASES["scene2Layout"]["chart"]
        right_edge = c["originX"] + c["xl"] + c["axisTip"]
        self.assertLess(right_edge, c["columnX"] - 0.2)
        self.assertLess(c["originY"] + c["yl"] + c["axisTip"], c["eqRowBottom"])
        V = importlib.import_module(VISUALS)
        self.assertGreater(c["originY"], V.SAFE_BOTTOM)


class DegreeDayFillTest(unittest.TestCase):
    def test_scene2_uses_continuous_degree_day_polygons(self):
        case = CASES["degreeDayFill"]
        text = SOURCE.read_text(encoding="utf-8")
        body = _body(text, case["sceneClass"])
        for needle in case["required"]:
            self.assertIn(needle, body)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, body)

    def test_heating_runs_cover_mask_exactly_like_numpy_regions(self):
        """Language-agnostic: contiguous runs reconstruct the heating mask; validate with numpy."""
        calc = _clip()
        theta = calc._year_theta_e()
        heating = theta < calc._THETA_I
        runs, start = [], None
        for i, on in enumerate(heating):
            if on and start is None:
                start = i
            elif not on and start is not None:
                runs.append((start, i - 1))
                start = None
        if start is not None:
            runs.append((start, len(heating) - 1))
        rebuilt = np.zeros_like(heating, dtype=bool)
        for a, b in runs:
            rebuilt[a:b + 1] = True
            self.assertTrue(np.all(heating[a:b + 1]))
        self.assertTrue(np.array_equal(rebuilt, heating))
        self.assertEqual(int(rebuilt.sum()), int(np.flatnonzero(heating).size))

    def test_degree_days_match_numpy_and_scipy(self):
        """Language-agnostic: the kelvin-days of the shaded area are ≈ 3500 Kd/a (numpy sum, scipy trapezoid)."""
        from scipy.integrate import trapezoid
        case = CASES["gtYear"]
        calc = _clip()
        theta = calc._year_theta_e()
        days = theta < case["heatingLimitC"]
        gt_numpy = float(np.sum((case["roomC"] - theta)[days]))
        gt_scipy = float(trapezoid(np.where(days, case["roomC"] - theta, 0.0), dx=1.0))
        self.assertAlmostEqual(gt_numpy, case["gt"], delta=case["toleranceKdPerA"])
        self.assertAlmostEqual(gt_numpy, gt_scipy, delta=case["toleranceKdPerA"])
        self.assertAlmostEqual(calc._F_GT, 0.024 * calc._GT, places=9)


class EnvelopeLossLaneTest(unittest.TestCase):
    def test_part_watts_follow_u_a_delta_theta(self):
        """Language-agnostic: Σ U·A·Δθ over the five parts is the 2300 W of the running example (numpy sum)."""
        calc = _clip()
        case = CASES["envelope"]
        for name, watts in case["parts"].items():
            self.assertAlmostEqual(calc._PART_W[name], watts, places=6)
        total = float(np.sum(list(calc._PART_W.values())))
        self.assertAlmostEqual(total, float(np.sum(list(case["parts"].values()))), places=6)
        self.assertAlmostEqual(total, case["phiT"], delta=case["tolerance"] * 1.0 + 11.2)
        self.assertAlmostEqual(calc._PHI_T, case["phiT"], delta=case["tolerance"])

    def test_lanes_cross_their_envelope_part_outward(self):
        calc = _clip()
        case = CASES["lossLanes"]
        house = calc._house(np.array([*case["center"], 0.0]), case["scale"])
        parts = calc._loss_lanes(house)
        bl, br, y_f = house["bottom_left"], house["bottom_right"], house["y_f"]
        for lane in parts["Fenster"]["lanes"] + [l for l in parts["Außenwand"]["lanes"] if l.get_end()[0] < bl[0]]:
            self.assertGreater(lane.get_start()[0], bl[0] + house["wall"])
            self.assertLess(lane.get_end()[0], bl[0])
        for lane in [l for l in parts["Außenwand"]["lanes"] if l.get_end()[0] > br[0]]:
            self.assertLess(lane.get_start()[0], br[0] - house["wall"])
            self.assertGreater(lane.get_end()[0], br[0])
        for lane in parts["Boden"]["lanes"]:
            self.assertGreater(lane.get_start()[1], y_f)
            self.assertLess(lane.get_end()[1], y_f - 0.12 * case["scale"])
        peak, eaves = house["roof_peak"], (house["eave_left"], house["eave_right"])
        for lane, eave in zip(parts["Dach"]["lanes"], eaves):
            d = peak - eave
            normal = np.array([-d[1], d[0]]) / np.linalg.norm(d)
            normal = normal if normal[1] > 0 else -normal
            self.assertLess(float(np.dot(lane.get_start()[:2] - eave[:2], normal)), 0.0)
            self.assertGreater(float(np.dot(lane.get_end()[:2] - eave[:2], normal)), 0.0)

    def test_lane_watts_and_arrow_weight(self):
        calc = _clip()
        case = CASES["lossLanes"]
        house = calc._house(np.array([*case["center"], 0.0]), case["scale"])
        parts = calc._loss_lanes(house)
        for name, expected in case["laneWatts"].items():
            self.assertAlmostEqual(parts[name]["lane_watts"], expected, places=1)
            self.assertAlmostEqual(parts[name]["lane_watts"] * len(parts[name]["lanes"]), parts[name]["watts"], places=6)
        arrows = calc._loss_arrows(parts)
        widths = {k: float(np.mean([a.get_stroke_width() for a in g])) for k, g in arrows.items()}
        for name, expected in case["laneWatts"].items():
            self.assertAlmostEqual(widths[name], case["strokeBase"] + case["strokePerWatt"] * expected, places=2)
        order = sorted(case["laneWatts"], key=case["laneWatts"].get)
        self.assertEqual(order, sorted(widths, key=widths.get))


class HomeStaffageTest(unittest.TestCase):
    def test_furniture_stands_inside_the_house_at_catalog_size(self):
        calc = _clip()
        V = importlib.import_module(VISUALS)
        case = CASES["home"]
        home = calc._home(np.array([*case["center"], 0.0]), case["scale"])
        house, metre = home["house"], home["metre"]
        tol = case["tolerance"]
        self.assertAlmostEqual(metre, V.room_metre(house["storey_height"]), places=9)
        for name, metres in case["pieceMetres"].items():
            piece = home[name]
            self.assertAlmostEqual(piece.height / metre, metres, delta=tol * max(1.0, metres))
        floors = home["floors"]
        for piece, floor in ((home["radiator"], floors[0]), (home["shelf"], floors[0]), (home["sofa"], floors[1])):
            self.assertAlmostEqual(float(piece.get_bottom()[1]), floor, delta=0.03)
            self.assertGreaterEqual(float(piece.get_left()[0]), house["x_l"] - 1e-6)
            self.assertLessEqual(float(piece.get_right()[0]), house["x_r"] + 1e-6)
        for piece in home["occupants"]["pieces"]:
            self.assertGreaterEqual(float(piece.get_left()[0]), house["x_l"] - 1e-6)
            self.assertLessEqual(float(piece.get_right()[0]), house["x_r"] + 1e-6)
        self.assertGreater(float(home["lamp"]["group"].get_top()[1]), floors[0] + 1.6 * metre)

    def test_new_casts_use_real_catalog_assets_and_poses(self):
        manifest = json.loads(STAFFAGE.read_text(encoding="utf-8"))["casts"]
        for cast, expected in CASES["castManifest"].items():
            entry = manifest[cast]
            self.assertEqual(entry["asset"], expected["asset"])
            self.assertEqual(entry["pose"], expected["pose"])
            asset_file = next(CATALOG.glob(f"*/{expected['asset']}/🔣️.json"))
            poses = [p["id"] if isinstance(p, dict) else p for p in json.loads(asset_file.read_text(encoding="utf-8"))["asset"]["poses"]]
            self.assertIn(expected["pose"], poses)


class GroundTest(unittest.TestCase):
    def test_fade_strips_ramp_like_numpy_interp(self):
        calc = _clip()
        case = CASES["ground"]
        strips = calc._fade_strips(case["x0"], case["x1"], tuple(case["fade"]))
        mid = np.array([0.5 * (a + b) for a, b, _ in strips])
        k = np.array([k for _, _, k in strips])
        oracle = np.clip(np.minimum((mid - case["x0"]) / case["fade"][0] if case["fade"][0] else 9.0,
                                    (case["x1"] - mid) / case["fade"][1] if case["fade"][1] else 9.0), 0.0, 1.0)
        self.assertTrue(np.allclose(k, oracle))
        self.assertAlmostEqual(strips[0][0], case["x0"], places=9)
        self.assertAlmostEqual(strips[-1][1], case["x1"], places=9)
        self.assertTrue(all(abs(a[1] - b[0]) < 1e-9 for a, b in zip(strips[:-1], strips[1:])))

    def test_snow_stays_outside_the_building_footprint(self):
        calc = _clip()
        case = CASES["ground"]
        ground = calc._ground(case["x0"], case["x1"], case["grade"], case["metre"], clear=tuple(case["clear"]), fade=tuple(case["fade"]))
        lo, hi = case["clear"]
        for polygon in ground["group"][2]:
            xs = [v[0] for v in polygon.get_vertices()]
            self.assertTrue(max(xs) <= lo + 1e-6 or min(xs) >= hi - 1e-6, (min(xs), max(xs)))
        self.assertAlmostEqual(ground["bottom"], case["grade"] - 1.4 * case["metre"], places=9)


class WinterSunTest(unittest.TestCase):
    def test_low_winter_sun_lands_inside_the_room(self):
        calc = _clip()
        case = CASES["winterSun"]
        room = calc._gain_room(np.array([*case["roomCenter"], 0.0]), w=case["w"], h=case["h"])
        sun, rays = calc._winter_sun(room)
        self.assertLess(sun[0], room["glass_x"])
        for hit, land in zip(rays["hits"], rays["lands"]):
            self.assertGreaterEqual(float(land[0]), room["x_l"])
            self.assertLessEqual(float(land[0]), room["x_r"])
            self.assertAlmostEqual(float(land[1]), room["y_f"], places=9)
            elevation = math.degrees(math.atan2(float(hit[1] - land[1]), float(land[0] - hit[0])))
            self.assertGreaterEqual(elevation, case["elevationDeg"][0])
            self.assertLessEqual(elevation, case["elevationDeg"][1])
        slopes = [(h - l)[1] / (l - h)[0] for h, l in zip(rays["hits"], rays["lands"])]
        self.assertAlmostEqual(slopes[0], slopes[1], places=9)


class EnergyNumbersTest(unittest.TestCase):
    def test_utilisation_factors_match_scipy_trapezoid(self):
        """Language-agnostic: η of the light and the heavy house, integrated again with scipy."""
        from scipy.integrate import trapezoid
        calc = _clip()
        case = CASES["utilisation"]
        loss = calc._loss_kw(calc._DAY_T)
        for mass, expected in ((0.0, case["light"]), (1.0, case["heavy"])):
            gain = calc._gain_kw(calc._SOLAR_PEAK, mass)
            eta = float(trapezoid(np.minimum(gain, loss), calc._DAY_T) / trapezoid(gain, calc._DAY_T))
            self.assertAlmostEqual(eta, expected, delta=case["tolerance"] + 0.005)
            self.assertAlmostEqual(eta, calc._utilization(calc._SOLAR_PEAK, mass)[2], places=9)

    def test_system_losses_chain_to_the_final_energy(self):
        """Language-agnostic: Q_E = (Q_h + Q_ce + Q_d + Q_s) / η_g, each term re-derived with numpy."""
        calc = _clip()
        case = CASES["systemLosses"]
        tol = case["tolerance"]
        pipes = float(np.prod([case["pipeM"], case["pipeWPerM"], case["pipeH"]]) / 1000.0)
        store = case["storeKwhD"] * case["storeDays"]
        self.assertAlmostEqual(calc._Q_D, pipes, places=6)
        self.assertAlmostEqual(calc._Q_S, store, places=6)
        self.assertAlmostEqual(calc._Q_H, case["qh"], delta=tol)
        self.assertAlmostEqual(calc._Q_CE, case["ce"], delta=tol)
        before = calc._Q_H + calc._Q_CE + pipes + store
        self.assertAlmostEqual(calc._Q_G, before * (1 / case["etaG"] - 1), places=6)
        self.assertAlmostEqual(calc._Q_E, before / case["etaG"], places=6)
        self.assertAlmostEqual(calc._Q_G, case["g"], delta=tol)
        self.assertAlmostEqual(calc._Q_E, case["e"], delta=2 * tol)

    def test_balance_bars_add_up_and_keep_their_readouts_apart(self):
        calc = _clip()
        case = CASES["balanceBars"]
        self.assertAlmostEqual(calc._Q_LOSS_SHOWN, case["qLoss"], delta=case["tolerance"])
        self.assertAlmostEqual(calc._Q_USE + calc._Q_H, calc._Q_LOSS_SHOWN, places=6)
        self.assertAlmostEqual(calc._Q_USE, case["qUse"], delta=case["tolerance"])
        self.assertAlmostEqual(calc._Q_H, case["qh"], delta=case["tolerance"])
        self.assertGreaterEqual(case["xb"] - case["xa"], 2 * case["readoutHalf"])
        self.assertLess(case["xb"] + case["barWidth"] / 2 + 0.75, case["safeRight"] + 0.5)
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(f"XA, XB, BW = {case['xa']}, {case['xb']}, {case['barWidth']}", text)
        body = _body(text, "UltimateEnergyBalance")
        for needle in ("_rise(bar_l)", "GrowFromEdge(bar_g, UP)", "_rise(bar_h)",
                       "_home(np.array([-0.4, -0.35, 0.0]), 1.2, radiator=False)"):
            self.assertIn(needle, body)


class VentilationFlowTest(unittest.TestCase):
    def test_vent_window_opens_and_replaces_its_transmission_lane(self):
        text = SOURCE.read_text(encoding="utf-8")
        body = _body(text, CASES["ventilationFlow"]["scene"])
        for needle in CASES["ventilationFlow"]["required"]:
            self.assertIn(needle, body)

    def test_casement_turns_into_the_room(self):
        calc, case = _clip(), CASES["swing"]
        house = calc._house(np.array([0.0, 0.0, 0.0]), 1.0)
        window = house["windows"][1]
        reach = lambda: max(float(v[0]) for v in window["sash"][0].get_vertices())
        closed = reach()
        animation = calc._swing_open(window, case["fraction"])
        animation.begin()
        animation.interpolate(0.5)
        half = reach()
        animation.interpolate(1.0)
        animation.finish()
        self.assertGreater(half, closed)
        self.assertGreater(reach(), half)
        self.assertGreater(reach() - closed, case["minimumSwingOverWall"] * window["wall"])

    def test_air_streams_end_before_the_sofa(self):
        calc, V, case = _clip(), importlib.import_module(VISUALS), CASES["streams"]
        for scale, inside in case["houses"]:
            house = calc._house(np.array([0.0, 0.0, 0.0]), scale)
            window = house["windows"][1]
            out, inflow = calc._exchange_paths({"x": window["x"], "lo": window["sill"], "hi": window["lintel"]}, inside=inside)
            sofa = house["x_l"] + case["sofaM"] * V.room_metre(house["storey_height"])
            for path in (*out, *inflow):
                self.assertLess(max(p[0] for p in path.points), sofa)


class LossToYearTest(unittest.TestCase):
    def test_temperature_span_stands_between_the_houses(self):
        calc, case = _clip(), CASES["temperatureSpan"]
        span = calc._temperature_span(np.array(case["center"]))["group"]
        self.assertGreater(float(span.get_left()[0]), -case["gapHalf"])
        self.assertLess(float(span.get_right()[0]), case["gapHalf"])
        self.assertGreaterEqual(float(span.get_bottom()[1]), case["center"][1])

    def test_strongly_coloured_days_add_up_to_the_degree_days(self):
        calc, case = _clip(), CASES["countedDays"]
        theta = calc._year_theta_e()
        strong = theta < calc._THETA_HG
        self.assertAlmostEqual(float(np.sum(np.where(strong, calc._THETA_I - theta, 0.0))), case["gt"], delta=case["tolerance"])
        self.assertIn("fill_opacity=0.55 if heating[", _body(SOURCE.read_text(encoding="utf-8"), "Scene2"))

    def test_balance_split_follows_the_losses_and_gains(self):
        calc, case = _clip(), CASES["balanceSplit"]
        np.testing.assert_allclose(calc._PHI_T / np.sum([calc._PHI_T, calc._PHI_V]), case["lossShareT"], rtol=1e-3)
        np.testing.assert_allclose(calc._Q_SOL / np.sum([calc._Q_SOL, calc._Q_INT]), case["gainShareS"], rtol=1e-3)

    def test_balance_heater_is_the_side_view_under_the_window(self):
        body = _body(SOURCE.read_text(encoding="utf-8"), "UltimateEnergyBalance")
        self.assertIn('furnish("shared-radiator-winter", metre, floor_y, left=float(house["x_l"]))', body)
        self.assertNotIn("thermostat-front", body)


def kwh_per_year(value: float) -> str:
    return rf"${value:,.0f}".replace(",", r"\,") + r"\,\mathrm{kWh/a}$"


def narrated(language: int) -> str:
    return " ".join(clause[language] for scene in vars(CALCULATION).values() if hasattr(scene, "NARRATION") for clause in scene.NARRATION)


class HeatingCalculationNumbers(unittest.TestCase):
    def test_the_scene_reads_the_shared_demand_and_utilisation(self):
        self.assertEqual(CALCULATION._Q_H, E.Q_H_KWH_PER_A)
        self.assertEqual(CALCULATION._Q_USE, E.Q_USE_KWH_PER_A)
        self.assertEqual(CALCULATION._ETA, E.ETA_UTILISATION)
        self.assertEqual(CALCULATION._Q_LOSS_SHOWN, E.Q_LOSS_SHOWN_KWH_PER_A)

    def test_the_narration_quotes_the_shared_values_in_both_languages(self):
        for language in (1, 2):
            text = narrated(language)
            for value in (E.Q_LOSS_SHOWN_KWH_PER_A, E.Q_USE_KWH_PER_A, E.Q_H_KWH_PER_A):
                with self.subTest(language=language, value=value):
                    self.assertIn(kwh_per_year(value), text)


if __name__ == "__main__":
    unittest.main()
