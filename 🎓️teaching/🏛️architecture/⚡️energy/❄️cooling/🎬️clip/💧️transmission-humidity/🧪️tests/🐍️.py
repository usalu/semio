"""🧪 Transmission and humidity clip: outer-leaf air tracks, inhabited houses, the wall card, psychrometric numbers (scipy and numpy cross-checks) and text collisions of every beat."""

from __future__ import annotations

import importlib
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
from scipy import optimize

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
CLIP = "🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.💧️transmission-humidity.🐍️"
VISUALS = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"


def clip():
    """🎬 The clip module under test."""
    return importlib.import_module(CLIP)


class CoolingTransmissionWindowTest(unittest.TestCase):
    def test_through_uses_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["required"], text)
        self.assertNotIn(CASES["forbid"], text)

    def test_narration_feedback_phrases(self):
        text = SOURCE.read_text(encoding="utf-8")
        for token in CASES["narration"]["required"]:
            with self.subTest(required=token):
                self.assertIn(token, text)
        for token in CASES["narration"]["forbid"]:
            with self.subTest(forbid=token):
                self.assertNotIn(token, text)

    def test_the_closed_sash_is_swapped_for_the_opened_one_and_open_window_is_not_used(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertNotIn("open_window", text)
        self.assertIn("window_opening", text)

    def test_both_houses_stand_on_the_ground_inhabited_at_the_house_metre_inside_the_frame(self):
        visuals = importlib.import_module(VISUALS)
        module, case = clip(), CASES["houses"]
        for x, scale, ground in ((module.B1_HOUSE_X, module.HOUSE_SCALE_B1, module.B1_GROUND_Y), (module.B3_HOUSE_X, module.HOUSE_SCALE_B3, -1.45)):
            built = module._house_at_ground(x, ground, scale)
            section = built["section"]
            metre = visuals.room_metre(section["storey_height"])
            self.assertEqual(len(built["occupants"]), case["pieceCount"])
            for piece in built["occupants"]:
                self.assertTrue(case["personMinM"] <= piece.height / metre <= case["personMaxM"])
                self.assertGreaterEqual(piece.get_left()[0], section["x_l"] - 0.05)
                self.assertLessEqual(piece.get_right()[0], section["x_r"] + 0.05)
            outline = np.array(section["outer"])
            self.assertAlmostEqual(float(outline[:, 1].min()), ground, delta=0.01)
            self.assertGreaterEqual(outline[:, 1].max() - outline[:, 1].min(), case["minHouseHeight"] * scale - 0.02)
            self.assertLessEqual(outline[:, 1].max(), visuals.SAFE_TOP)
            self.assertGreaterEqual(float(section["windows"][0]["outer"]) - case["flowReach"], visuals.SAFE_LEFT)

    def test_summer_house_uses_the_warm_environment_casts(self):
        visuals = importlib.import_module(VISUALS)
        self.assertEqual(visuals.HOUSE_OCCUPANTS_SUMMER[0][0], "cooling-internal-gains-seated-worker")
        manifest = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧍️staffage.🐍️")._manifest()["casts"]
        self.assertEqual(manifest["cooling-internal-gains-seated-worker"]["environment"], "indoor-warm-summer")


class CoolingPsychrometricTest(unittest.TestCase):
    def test_loads_of_the_ventilation_video_are_reproduced(self):
        module, n = clip(), CASES["numbers"]
        self.assertEqual((module.W_SENS, module.W_LAT, module.W_OPAQUE), (n["sensible"], n["latent"], n["opaque"]))
        self.assertEqual(module.W_SENS + module.W_LAT, n["sumVentilation"])
        self.assertEqual(module.W_SENS + module.W_LAT + module.W_OPAQUE, n["total"])
        self.assertAlmostEqual(module.UA_OPAQUE, n["ua"], delta=0.05)
        sens = np.array([module.V_DOT, module.C_LUFT, module.D_THETA]).prod()
        lat = np.array([module.RHO_AIR, module.R_LAT, module.D_X, module.V_DOT / 3600.0]).prod()
        self.assertAlmostEqual(sens, 448.8, places=1)
        self.assertAlmostEqual(lat, 808.5, places=1)
        self.assertAlmostEqual(lat, module.Q_LAT, places=6)

    def test_humidity_ratio_gap_matches_delta_x_at_equal_relative_humidity(self):
        module, n = clip(), CASES["numbers"]
        self.assertAlmostEqual(module.X_E - module.X_I, n["deltaX"], places=9)
        phi_e = module.X_E / 1000.0 * module.PRESSURE_KPA / (0.622 + module.X_E / 1000.0) / module.saturation_kpa(module.THETA_E)
        self.assertAlmostEqual(phi_e, 0.5, delta=0.01)
        self.assertEqual(module.THETA_E - module.THETA_I, n["deltaTheta"])
        self.assertEqual(module.THETA_EQ - module.THETA_I, n["deltaThetaEq"])

    def test_dew_point_agrees_with_a_numerical_inversion_of_the_saturation_curve(self):
        module, n = clip(), CASES["numbers"]
        vapour = module.PRESSURE_KPA * (module.X_E / 1000.0) / (0.622 + module.X_E / 1000.0)
        root = optimize.brentq(lambda theta: module.saturation_kpa(theta) - vapour, 0.0, 40.0)
        self.assertAlmostEqual(module.THETA_DEW, root, places=6)
        self.assertAlmostEqual(module.THETA_DEW, n["dewPoint"], delta=0.05)
        self.assertLess(module.THETA_DEW, module.THETA_WRG)
        self.assertAlmostEqual(module.THETA_WRG, n["afterHx"], places=6)

    def test_saturation_pressure_matches_the_buck_equation(self):
        module = clip()
        for theta in (10.0, 20.0, 26.0, 32.0, 40.0):
            buck = 0.61121 * np.exp((18.678 - theta / 234.5) * (theta / (257.14 + theta)))
            self.assertAlmostEqual(module.saturation_kpa(theta), float(buck), delta=0.01 * float(buck))

    def test_chart_places_room_outdoor_and_dew_point_inside_the_axes(self):
        module = clip()
        o, w, h = module.CHART_O, module.CHART_W, module.CHART_H
        for x, theta in ((module.X_I, module.THETA_I), (module.X_E, module.THETA_E), (module.X_E, module.THETA_I), (module.X_E, module.THETA_DEW), (module.X_E, module.THETA_WRG)):
            p = module._psy(x, theta)
            self.assertTrue(o[0] < p[0] < o[0] + w and o[1] < p[1] < o[1] + h)
        self.assertLess(float(module._psy(0, module.CHART_T[0])[0]), 4.0)
        self.assertLessEqual(o[0] + w, CASES["frame"]["chartRightLimit"])
        dew = module._psy(module.X_E, module.THETA_DEW)
        sat = module._psy(module.humidity_ratio(module.THETA_DEW, 1.0), module.THETA_DEW)
        self.assertTrue(np.allclose(dew, sat, atol=1e-6))


class CoolingWallCardTest(unittest.TestCase):
    def test_base_insulation_gives_the_example_wall_u_value(self):
        module, n = clip(), CASES["numbers"]
        self.assertAlmostEqual(module.wall_u(module.D_INSULATION_BASE), n["wallU"], places=9)
        self.assertLess(module.wall_u(module.D_INSULATION_LOW_U), n["wallU"])
        resistance = module.R_SI + module.R_SE + sum((module.D_INSULATION_BASE if d is None else d) / lam for _k, d, lam in module.WALL_BUILDUP)
        self.assertAlmostEqual(1.0 / resistance, n["wallU"], places=9)

    def test_profile_drops_most_in_the_insulation_and_the_layers_carry_one_flux(self):
        module = clip()
        d = module.D_INSULATION_BASE
        nodes = np.array(module.wall_profile(d))
        self.assertAlmostEqual(nodes[0], module.THETA_EQ, places=9)
        self.assertAlmostEqual(nodes[-1], module.THETA_I, places=9)
        drops = -np.diff(nodes)
        self.assertTrue(np.all(drops > 0))
        resistances = np.array([module.R_SE, module.WALL_BUILDUP[3][1] / module.WALL_BUILDUP[3][2], d / module.WALL_BUILDUP[2][2], module.WALL_BUILDUP[1][1] / module.WALL_BUILDUP[1][2], module.WALL_BUILDUP[0][1] / module.WALL_BUILDUP[0][2], module.R_SI])
        flux = drops / resistances
        self.assertTrue(np.allclose(flux, flux[0]))
        self.assertAlmostEqual(flux[0], module.wall_u(d) * module.D_THETA_EQ, places=9)
        self.assertGreater(drops[2] / drops.sum(), 0.8)

    def test_sol_air_roof_temperature(self):
        module, n = clip(), CASES["numbers"]
        self.assertAlmostEqual(module.THETA_ROOF, n["roofSurface"], places=6)
        self.assertAlmostEqual(module.THETA_ROOF - module.THETA_E, module.ABSORPTION * module.IRRADIANCE / module.H_EXTERNAL, places=9)

    def test_card_stays_left_of_the_house_and_inside_the_frame_for_both_insulation_thicknesses(self):
        visuals = importlib.import_module(VISUALS)
        module, frame = clip(), CASES["frame"]
        for d in (module.D_INSULATION_BASE, module.D_INSULATION_LOW_U):
            _strip, x0, x1 = module._wall_strip(d)
            self.assertGreaterEqual(x0 - 0.45, visuals.SAFE_LEFT)
            self.assertLessEqual(x1 + 0.45, frame["cardRightLimit"])
            _line, points = module._profile_line(d)
            ys = [p[1] for p in points]
            self.assertTrue(np.all(np.diff(ys) <= 1e-9) or np.all(np.diff(ys[::-1]) >= -1e-9))

    def test_area_bars_scale_with_the_areas(self):
        module = clip()
        self.assertAlmostEqual(module.UA_OPAQUE, module.U_ROOF * module.A_ROOF + module.U_WALL * module.A_WALL, places=9)
        self.assertAlmostEqual(module.A_ROOF + module.A_WALL, 298.0)


class CoolingTransmissionTextCollisionTest(unittest.TestCase):
    """🔤 Both beats run through the layout guard after every play; only the known caption-line notices of typeset captions may remain."""

    @staticmethod
    def conflicts(beat: str) -> list[str]:
        from manim import Scene, tempconfig

        visuals = importlib.import_module(VISUALS)
        module, found, original = clip(), [], Scene.play

        def play(self, *args, **kwargs):
            original(self, *args, **kwargs)
            found.extend(c for c in visuals.layout_conflicts(self) if "caption has" not in c)

        with tempfile.TemporaryDirectory() as folder, tempconfig({"dry_run": True, "write_to_movie": False, "disable_caching": True, "media_dir": folder, "verbosity": "ERROR",
                                                                  "quality": "low_quality", "progress_bar": "none", "preview": False}):
            Scene.play = play
            try:
                getattr(module, beat)().render()
            finally:
                Scene.play = original
        return found

    def test_no_text_collides_with_text_or_graphics_at_any_play_boundary(self):
        for beat in ("Beat1_TransmissionOpaque", "Beat3_LueftungslastImSommer"):
            with self.subTest(beat=beat):
                self.assertEqual(self.conflicts(beat), [])


if __name__ == "__main__":
    unittest.main()
