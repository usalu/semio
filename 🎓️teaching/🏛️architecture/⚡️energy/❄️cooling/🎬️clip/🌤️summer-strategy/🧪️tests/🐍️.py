"""🧪 Kühlung summer strategy blinds and purge tracks sit on the outer leaf."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"


class CoolingSummerWindowTest(unittest.TestCase):
    def test_blinds_and_through_use_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        for needle in CASES["required"]:
            self.assertIn(needle, text)
        for needle in CASES["forbid"]:
            self.assertNotIn(needle, text)

    def test_house_windows_detailed_outer_leaf_casements(self):
        """🪟 Overview house sash sits on the outer leaf with joinery like the improved heating houses."""
        import importlib

        import numpy as np

        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["casements"]
        for needle in case["required"]:
            self.assertIn(needle, text)

        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        module = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.🌤️summer-strategy.🐍️"
        )
        hs = module.detail_house_windows(
            visuals.house_section(np.array([-3.85, -0.05, 0.0]), scale=case["scale"])
        )
        outer = hs["bottom_left"][0]
        for window in hs["windows"]:
            self.assertAlmostEqual(window["outer"], outer, delta=case["outer_tolerance"])
            self.assertGreaterEqual(len(window["joinery"]), case["min_joinery"])
            self.assertGreaterEqual(len(window["sash"][1]), case["min_muntins"])
            xs = [v[0] for v in window["sash"][0].get_vertices()]
            self.assertAlmostEqual(min(xs), outer, delta=case["outer_tolerance"])
            self.assertGreaterEqual(float(window["sash"][0].get_stroke_width()), case["min_sash_stroke"])
            for line in window["joinery"]:
                self.assertEqual(line.get_stroke_color(), window["sash"][0].get_stroke_color())

    def test_window_shading_uses_shared_window_blind_at_the_house_metre(self):
        """🪟 Sonnenschutz on the house is the shared window_blind at the house metre — real lamellae, head box on the lintel, never stretched."""
        import importlib

        import numpy as np

        text = SOURCE.read_text(encoding="utf-8")
        blinds_fn = text.split("def _blinds(")[1].split("\ndef ")[0]
        case = CASES["blinds"]
        for needle in case["required"]:
            self.assertIn(needle, blinds_fn)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, text)
        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.🌤️summer-strategy.🐍️")
        house = visuals.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE)
        metre = visuals.room_metre(house["storey_height"])
        blinds = module._blinds(house)
        self.assertEqual(len(blinds), len(house["windows"]))
        for window, blind in zip(house["windows"], blinds):
            glyph = visuals.window_blind(window, metre)
            chord = float(np.linalg.norm(glyph["slats"][0][1] - glyph["slats"][0][0]))
            self.assertAlmostEqual(chord, visuals.RAFFSTORE_LAMELLA_M * metre)
            self.assertAlmostEqual(glyph["ys"][0] - glyph["ys"][1], visuals.RAFFSTORE_PITCH_M * metre)
            self.assertAlmostEqual(blind.height, (window["lintel"] - window["sill"]) + (visuals.RAFFSTORE_HEAD_M[1] + 0.03) * metre, places=6)
            self.assertLess(blind.get_right()[0], window["outer"])

    def test_overview_house_fills_the_free_band_and_is_inhabited_at_true_scale(self):
        """🏠 Beat 1 overview: house at least 4.4 x 3.9 u inside the safe band, one worker and one reader at the house metre, left of the staircase."""
        import importlib

        import numpy as np

        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.🌤️summer-strategy.🐍️")
        case = CASES["overview"]
        house = module.detail_house_windows(visuals.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE))
        outline = np.array(house["outer"])
        self.assertGreaterEqual(outline[:, 0].max() - outline[:, 0].min(), case["minHouseWidth"])
        self.assertGreaterEqual(outline[:, 1].max() - outline[:, 1].min(), case["minHouseHeight"])
        self.assertGreaterEqual(outline[:, 0].min(), visuals.SAFE_LEFT)
        self.assertLessEqual(outline[:, 0].max(), case["stepsLeftEdge"] - 0.1)
        self.assertGreaterEqual(outline[:, 1].min(), visuals.SAFE_BOTTOM)
        self.assertLessEqual(outline[:, 1].max(), visuals.SAFE_TOP)
        metre = visuals.room_metre(house["storey_height"])
        furnished = visuals.furnish_house(house, occupants=visuals.HOUSE_OCCUPANTS_SUMMER)
        self.assertEqual(len(furnished["pieces"]), case["pieceCount"])
        person = module._person(house, module.HOUSE_CENTER[0] + module.PERSON_DX * module.HOUSE_SCALE)
        self.assertTrue(case["personMinM"] <= person.height / metre <= case["personMaxM"])

    def test_envelope_stroke_tracks_house_outer_silhouette(self):
        """🏠 Red Hülle path uses house_section.outer — no offset past the white eaves."""
        import importlib

        import numpy as np

        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat1_LastZuerstSenken")[1].split("\nclass ")[0]
        case = CASES["envelope"]
        for needle in case["required"]:
            self.assertIn(needle, beat)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, beat)

        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        hs = visuals.house_section(np.array([0.0, 0.0, 0.0]), scale=CASES["envelope"]["silhouette"]["scale"])
        outer = hs["outer"]
        case_pts = CASES["envelope"]["silhouette"]
        self.assertEqual(len(outer), case_pts["count"])
        drop = np.array([0.0, -case_pts["roof_depth"] * case_pts["scale"], 0.0])
        self.assertTrue(np.allclose(outer[2], hs["eave_left"] + drop))
        self.assertTrue(np.allclose(outer[3], hs["eave_left"]))
        self.assertTrue(np.allclose(outer[4], hs["roof_peak"]))
        self.assertTrue(np.allclose(outer[5], hs["eave_right"]))
        self.assertTrue(np.allclose(outer[6], hs["eave_right"] + drop))
        self.assertAlmostEqual(outer[0][0], hs["bottom_left"][0], places=9)
        self.assertAlmostEqual(outer[0][1], hs["floor"].get_bottom()[1], places=9)
        self.assertAlmostEqual(outer[1][1], hs["roof_wall_outer_top"], places=9)
        self.assertAlmostEqual(outer[7][1], hs["roof_wall_outer_top"], places=9)
        self.assertAlmostEqual(outer[8][0], hs["bottom_right"][0], places=9)
        self.assertLessEqual(outer[3][0], hs["bottom_left"][0] + 1e-9)
        self.assertGreaterEqual(outer[5][0], hs["bottom_right"][0] - 1e-9)
        self.assertAlmostEqual(outer[3][0], hs["bottom_left"][0] - case_pts["eave"] * case_pts["scale"], places=9)
        self.assertAlmostEqual(outer[5][0], hs["bottom_right"][0] + case_pts["eave"] * case_pts["scale"], places=9)

    def test_narration_feedback_phrases(self):
        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["narration"]
        for token in case["required"]:
            with self.subTest(required=token):
                self.assertIn(token, text)
        for token in case["forbid"]:
            with self.subTest(forbid=token):
                self.assertNotIn(token, text)


def _box(mob):
    return float(mob.get_left()[0]), float(mob.get_right()[0]), float(mob.get_bottom()[1]), float(mob.get_top()[1])


def _overlap(a, b, margin=0.0):
    return min(a[1], b[1]) - max(a[0], b[0]) > margin and min(a[3], b[3]) - max(a[2], b[2]) > margin


def _modules():
    import importlib

    return (importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"),
            importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.🌤️summer-strategy.🐍️"))


class SummerStrategyStaircaseTest(unittest.TestCase):
    def test_shares_fall_step_by_step_and_rows_follow_their_trackers(self):
        kit, module = _modules()
        case = CASES["rows"]
        self.assertEqual(list(module.SHARES), case["shares"])
        self.assertTrue(all(a > b for a, b in zip(module.SHARES[:-1], module.SHARES[1:])))
        rows = module._rows()
        self.assertEqual(len(rows), case["count"])
        for i, row in enumerate(rows):
            self.assertAlmostEqual(row["tracker"].get_value(), module.SHARES[max(0, i - 1)])
            row["tracker"].set_value(module.SHARES[i])
            row["fill"].update(0)
            expected = module.SHARES[i] * module.ROW_LEN - 0.06
            self.assertAlmostEqual(float(row["fill"].width), expected, delta=1e-6)
            self.assertAlmostEqual(float(row["fill"].get_left()[0]), module.ROW_X0 + 0.03, delta=1e-6)

    def test_row_texts_keep_apart_inside_the_free_band_in_every_state(self):
        kit, module = _modules()
        case = CASES["rows"]
        rows = module._rows()
        for state in case["states"]:
            boxes = []
            for i, row in enumerate(rows):
                value = module.SHARES[max(0, i - 1)] + state * (module.SHARES[i] - module.SHARES[max(0, i - 1)])
                row["tracker"].set_value(value)
                row["pct"].update(0)
                boxes += [(f"head{i}", _box(row["head"])), (f"pct{i}", _box(row["pct"])), (f"tag{i}", _box(row["tag"]))]
                self.assertFalse(_overlap(_box(row["head"]), _box(row["track"]), 0.0), f"head{i} clear of its bar")
            for a, first in enumerate(boxes):
                for second in boxes[a + 1:]:
                    self.assertFalse(_overlap(first[1], second[1], -case["margin"]), f"{state}: {first[0]} x {second[0]}")
            for name, (left, right, bottom, top) in boxes:
                self.assertTrue(left >= kit.SAFE_LEFT and right <= kit.SAFE_RIGHT and top <= kit.SAFE_TOP and bottom >= kit.SAFE_BOTTOM, name)
        ys = [row["y"] for row in rows]
        self.assertEqual(ys, sorted(ys, reverse=True))
        chip = module._back_chip("← Lüftung · Kapitel 5: Zu-/Abluft · Wärmerückgewinnung").move_to([2.9, module.CHIP_Y, 0.0])
        self.assertLess(float(chip.get_top()[1]), float(rows[-1]["track"].get_bottom()[1]) - 0.05)
        self.assertGreater(float(chip.get_bottom()[1]), float(-2.42) + 0.0)

    def test_house_sun_and_beams_fit_the_frame(self):
        kit, module = _modules()
        case = CASES["beams"]
        house = module.detail_house_windows(kit.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE))
        beams = kit.sun_beams(house, module.ELEV_SUMMER, per_window=case["perWindow"], reach=module.SUN_REACH, hot=True)
        self.assertEqual((module.ELEV_SUMMER, module.SUN_REACH), (case["elevation"], case["reach"]))
        sun = kit.sun_corona(beams["sun_c"], scale=0.45)
        self.assertGreaterEqual(float(sun.disc.get_left()[0]), kit.SAFE_LEFT)
        self.assertLessEqual(float(sun.get_top()[1]), kit.SAFE_TOP + 0.5)
        for _start, _hit, land in beams["paths"]:
            self.assertLess(float(land[0]), float(house["x_r"]))

    def test_sun_rays_cross_the_glass_and_never_the_parapet(self):
        kit, module = _modules()
        house = module.detail_house_windows(kit.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE))
        per_window = CASES["beams"]["perWindow"]
        beams = kit.sun_beams(module._sunlit(house, module.ELEV_SUMMER), module.ELEV_SUMMER, per_window=per_window, reach=module.SUN_REACH, hot=True)
        for index, (_start, hit, land) in enumerate(beams["paths"]):
            window = house["windows"][index // per_window]
            inner = float(np.interp(house["x_l"], [hit[0], land[0]], [hit[1], land[1]]))
            tip = min(house["outer"], key=lambda p: float(p[0]))
            passing = float(np.interp(tip[0], [_start[0], hit[0]], [_start[1], hit[1]]))
            self.assertLess(passing, float(tip[1]), "ray clear of the eaves")
            self.assertLess(hit[1], window["lintel"])
            self.assertGreater(inner, window["sill"])

    def test_each_storey_has_its_own_night_air_exchange(self):
        kit, module = _modules()
        house = module.detail_house_windows(kit.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE))
        slab = float(house["level_1"].get_center()[1])
        for window, side in zip(house["windows"], (-1.0, 1.0)):
            for inward in (False, True):
                points = np.array(module._through(window, inward=inward).points)
                self.assertTrue(np.all(side * (points[:, 1] - slab) > 0.0))

    def test_hrv_ducts_reach_the_facade_and_both_storeys_and_clear_the_occupants(self):
        kit, module = _modules()
        house = module.detail_house_windows(kit.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE))
        hrv = module._hrv(house)
        occupants = kit.furnish_house(house, occupants=kit.HOUSE_OCCUPANTS_SUMMER)["group"]
        self.assertGreaterEqual(float(hrv["unit"].get_left()[0]), float(house["x_l"]))
        self.assertLessEqual(float(hrv["unit"].get_right()[0]), float(house["x_r"]))
        self.assertLess(float(hrv["unit"].get_top()[1]), float(house["roof_peak"][1]))
        case, face, deck = CASES["hrv"], float(house["bottom_right"][0]), float(house["level_1"].get_bottom()[1])
        for name in ("outdoor", "exhaust"):
            self.assertGreater(max(x for x, _y in hrv["runs"][name]), face + case["facadePastM"])
        for upper, riser in (("supply", "supply_riser"), ("extract_inlet", "extract")):
            self.assertGreater(min(y for _x, y in hrv["runs"][upper]), float(house["level_1"].get_top()[1]))
            self.assertLess(min(y for _x, y in hrv["runs"][riser]), deck)
        for name, run in hrv["runs"].items():
            for (xa, ya), (xb, yb) in zip(run, run[1:]):
                self.assertTrue(abs(xa - xb) < 1e-9 or abs(ya - yb) < 1e-9, name)
            pts = np.concatenate([np.linspace(a, b, 60) for a, b in zip(np.array(run, dtype=float), np.array(run, dtype=float)[1:])])
            self.assertTrue(np.all(pts[:, 0] >= house["x_l"] - 1e-6) and np.all(pts[:, 1] <= house["roof_peak"][1]))
            for piece in occupants:
                left, right, bottom, top = _box(piece)
                gap = module.DUCT_W / 2 + case["clearOfOccupants"]
                piece_box = (left - gap, right + gap, bottom, top)
                inside = (pts[:, 0] > piece_box[0]) & (pts[:, 0] < piece_box[1]) & (pts[:, 1] > piece_box[2]) & (pts[:, 1] < piece_box[3])
                self.assertFalse(inside.any())

    def test_cooler_hangs_under_the_deck_inside_the_room(self):
        kit, module = _modules()
        house = module.detail_house_windows(kit.house_section(module.HOUSE_CENTER, scale=module.HOUSE_SCALE))
        cooler = module._cooler(house)
        unit = cooler["unit"]
        self.assertLess(float(unit.get_top()[1]), float(house["level_1"].get_bottom()[1]))
        self.assertGreater(float(unit.get_left()[0]), float(house["x_l"]))
        self.assertLess(float(unit.get_right()[0]), float(house["x_r"]))
        metre = kit.room_metre(house["storey_height"])
        self.assertAlmostEqual(float(unit.width) / metre, 0.85, delta=0.05)
        for jet in cooler["jets"]:
            self.assertLess(float(jet.get_bottom()[1]), float(unit.get_bottom()[1]))
            self.assertGreater(float(jet.get_bottom()[1]), float(house["y_f"]))


class SorptionStateTest(unittest.TestCase):
    def test_wheel_and_humidifier_keep_enthalpy_the_exchanger_keeps_humidity(self):
        from scipy.optimize import brentq

        kit, module = _modules()
        case = CASES["dec"]
        states = [tuple(s) for s in case["states"]]
        self.assertEqual(list(module.DEC_STATES), states)
        self.assertEqual(module.DEC_STATES[0][1], case["outdoorHumidity"])
        h = [module.moist_air_enthalpy(t, x) for t, x in states]
        self.assertAlmostEqual(h[0], h[1], delta=case["enthalpyTolerance"])
        self.assertAlmostEqual(h[2], h[3], delta=case["enthalpyTolerance"])
        self.assertEqual(states[1][1], states[2][1])
        self.assertLess(h[2], h[1])
        dry_t = brentq(lambda t: 1.006 * t + states[1][1] / 1000.0 * (2501.0 + 1.86 * t) - h[0], 0.0, 100.0)
        self.assertAlmostEqual(dry_t, states[1][0], delta=case["dryTemperatureTolerance"])

    def test_profile_dots_sit_over_their_stations_and_inside_the_band(self):
        kit, module = _modules()
        profile = module._profile()
        for dot_t, dot_x, x in zip(profile["dots_t"], profile["dots_x"], module.STATION_X):
            for dot in (dot_t, dot_x):
                self.assertAlmostEqual(float(dot.get_center()[0]), x, places=9)
                self.assertGreaterEqual(float(dot.get_bottom()[1]), module.PROFILE_BOTTOM - 1e-9)
                self.assertLessEqual(float(dot.get_top()[1]), module.PROFILE_BOTTOM + module.PROFILE_HEIGHT + 0.07)
        temps = [float(d.get_center()[1]) for d in profile["dots_t"]]
        self.assertTrue(temps[1] > temps[0] > temps[3] and temps[1] > temps[2] > temps[3])
        gaps = [abs(a - b) for a, b in zip(temps, [float(d.get_center()[1]) for d in profile["dots_x"]])]
        self.assertTrue(all(gap > 0.11 for gap in gaps), gaps)

    def test_profile_legend_and_humidity_readouts_keep_clear_of_lines_and_texts(self):
        kit, module = _modules()
        profile = module._profile()
        ends = [_box(label) for side in ("start", "end") for label in profile[side]]
        for a, first in enumerate(ends):
            for second in ends[a + 1:]:
                self.assertFalse(_overlap(first, second, 0.0))
        for seg in profile["theta"] + profile["humid"]:
            samples = np.linspace(seg.get_start(), seg.get_end(), 40)
            for left, right, bottom, top in ends:
                self.assertFalse(((samples[:, 0] > left) & (samples[:, 0] < right) & (samples[:, 1] > bottom) & (samples[:, 1] < top)).any())
        reads = [kit.math_label(rf"{kit.label_number(x, 1 if x % 1 else 0)}\,\mathrm{{g/kg}}", at=np.array([sx, 1.05 + 0.28, 0.0]), size=module.LABEL_FONT_SIZE - 2) for sx, (_t, x) in zip(module.STATION_X, module.DEC_STATES)]
        for a, first in enumerate(reads):
            for second in reads[a + 1:]:
                self.assertFalse(_overlap(_box(first), _box(second), -0.05))


class DayChartTest(unittest.TestCase):
    def test_crossing_hours_match_a_root_finder_and_split_open_from_closed(self):
        from scipy.optimize import brentq

        kit, module = _modules()
        case = CASES["day"]
        first, second = module._cross_hours()
        root1 = brentq(lambda h: float(module._outdoor_c(h)) - case["limit"], 9.0, 13.0)
        root2 = brentq(lambda h: float(module._outdoor_c(h)) - case["limit"], 15.0, 23.0)
        self.assertAlmostEqual(first, root1, delta=1e-6)
        self.assertAlmostEqual(second, root2, delta=1e-6)
        self.assertAlmostEqual(first, case["cross"][0], delta=case["crossTolerance"])
        self.assertAlmostEqual(second, case["cross"][1], delta=case["crossTolerance"])
        hours = np.linspace(0, 24, 241)
        outdoor = module._outdoor_c(hours)
        open_window = (hours < first) | (hours > second)
        self.assertTrue(np.all(outdoor[open_window] < case["limit"] + 1e-9))
        self.assertTrue(np.all(outdoor[~open_window] >= case["limit"] - 1e-9))
        self.assertAlmostEqual(float(module._outdoor_c(15.0)), module.OUTDOOR_MEAN_C + module.OUTDOOR_AMP_K)

    def test_room_response_matches_the_first_order_ode(self):
        from scipy.integrate import solve_ivp

        kit, module = _modules()
        case = CASES["day"]
        for kind, r in module.ROOM_RESPONSE.items():
            def rhs(t, y, r=r):
                drive = r["gain"] * (float(module._outdoor_c(t)) - module.OUTDOOR_MEAN_C) + module.OUTDOOR_MEAN_C + r["offset_k"]
                return [(drive - y[0]) / r["tau_h"]]

            span = 24.0 * case["odeDays"]
            solution = solve_ivp(rhs, (0.0, span), [module.OUTDOOR_MEAN_C + r["offset_k"]], t_eval=np.linspace(span - 24.0, span, 241), rtol=1e-9, atol=1e-9)
            ours = module._room_c(solution.t, kind)
            amplitude = (solution.y[0].max() - solution.y[0].min()) / 2
            ours_amplitude = (ours.max() - ours.min()) / 2
            self.assertAlmostEqual(amplitude, ours_amplitude, delta=case["ampTolerance"])
            lag_numeric = (solution.t[np.argmax(solution.y[0])] % 24.0)
            lag_ours = (solution.t[np.argmax(ours)] % 24.0)
            self.assertAlmostEqual(lag_numeric, lag_ours, delta=case["phaseToleranceH"])
        hours = np.linspace(0, 24, 241)
        self.assertAlmostEqual(float(module._room_c(hours, "bare").max()), case["bareMaxC"], delta=0.1)
        self.assertLessEqual(float(module._room_c(hours, "managed").max()), case["managedMaxC"])
        self.assertLess(float(module._room_c(hours, "managed").max() - module._room_c(hours, "managed").min()), 0.25 * float(module._room_c(hours, "bare").max() - module._room_c(hours, "bare").min()))

    def test_chart_texts_keep_apart_and_inside_the_frame(self):
        kit, module = _modules()
        for name, chart in (("day", module._outdoor_chart()), ("mass", module._mass_chart())):
            texts = [m for m in chart["frame"][1]][5:] + [chart["frame"][3], chart["frame"][4], *chart["frame"][5]] + ([chart["legend"]] if "legend" in chart else [])
            boxes = [(f"{name}{i}", _box(m)) for i, m in enumerate(texts)]
            for a, first in enumerate(boxes):
                for second in boxes[a + 1:]:
                    self.assertFalse(_overlap(first[1], second[1], -CASES["charts"]["margin"]), f"{first[0]} x {second[0]}")
            for label, (left, right, bottom, top) in boxes:
                self.assertTrue(left >= kit.SAFE_LEFT and right <= kit.SAFE_RIGHT and top <= kit.SAFE_TOP, label)


class SummerStrategyFlowChartTest(unittest.TestCase):
    """🧭 The operating rule: borders pulse instead of boxes, the token keeps to the arrows and no text of any beat collides."""

    def test_ring_pulse_leaves_text_size_and_fill_alone(self):
        from manim import ORIGIN

        kit, module = _modules()
        boxed = module.chip("Natürlich lüften", module.P_CYAN).move_to(ORIGIN)
        before = [np.array(m.points) for m in boxed.family_members_with_points()]
        fill, width = float(boxed[0].get_fill_opacity()), float(boxed[0].get_stroke_width())
        animation = module._ring_pulse(boxed).build()
        animation.begin()
        animation.interpolate(0.5)
        self.assertGreater(float(boxed[0].get_stroke_width()), 1.5 * width)
        self.assertAlmostEqual(float(boxed[0].get_fill_opacity()), fill, places=6)
        for old, new in zip(before, boxed.family_members_with_points()):
            np.testing.assert_allclose(new.points, old, atol=1e-9)

    def test_token_rides_only_along_its_arrow(self):
        import tempfile
        from types import SimpleNamespace

        from manim import Scene, tempconfig

        kit, module = _modules()
        route = [np.array(p, dtype=float) for p in ((0, 0, 0), (0, -1, 0), (2, -1, 0))]
        token, seen = {}, []

        class Ride(Scene):
            def construct(self):
                animation = module._ride(token, SimpleNamespace(route=route), module.P_CYAN)
                token["dot"].add_updater(lambda dot: seen.append(dot.get_center()))
                self.play(animation)

        with tempfile.TemporaryDirectory() as folder, tempconfig({"dry_run": True, "write_to_movie": False, "disable_caching": True, "media_dir": folder,
                                                                  "verbosity": "ERROR", "quality": "low_quality", "progress_bar": "none"}):
            Ride().render()
        self.assertGreater(len(seen), 5)
        for x, y, _z in seen:
            self.assertLess(min(abs(x), abs(y + 1.0)), 1e-6)
        np.testing.assert_allclose(token["dot"].get_center(), route[-1], atol=1e-6)

    def test_operating_rule_uses_no_growing_pulse(self):
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat3_KomfortStrategie")[1]
        for needle in CASES["chart"]["forbid"]:
            self.assertNotIn(needle, beat)

    def test_no_text_collides_at_any_play_boundary(self):
        import tempfile

        from manim import Scene, tempconfig

        kit, module = _modules()
        original = Scene.play
        for beat in CASES["beats"]:
            found = []

            def play(scene, *args, **kwargs):
                original(scene, *args, **kwargs)
                found.extend(c for c in kit.layout_conflicts(scene) if "caption has" not in c)

            with self.subTest(beat=beat), tempfile.TemporaryDirectory() as folder, tempconfig({"dry_run": True, "write_to_movie": False, "disable_caching": True, "media_dir": folder,
                                                                                               "verbosity": "ERROR", "quality": "low_quality", "progress_bar": "none"}):
                Scene.play = play
                try:
                    getattr(module, beat)().render()
                finally:
                    Scene.play = original
                self.assertEqual(found, [])


if __name__ == "__main__":
    unittest.main()
