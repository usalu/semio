"""🧪 Solar-gains house keeps outer casements; loss path arrows stay hidden."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"


def _beat5(text: str) -> str:
    start = text.index("class Beat5_Verschattung")
    end = text.find("\nclass ", start + 1)
    return text[start:] if end < 0 else text[start:end]


class SolarHouseGuidesTest(unittest.TestCase):
    def test_loss_path_arrows_are_hidden(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn("flow_guides(loss_paths", text)
        self.assertIn(CASES["lossGuides"]["required"], text)
        self.assertNotIn("FadeIn(loss_guides)", text)

    def test_irradiance_wall_is_translucent(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(f"set_fill(opacity={CASES['irradianceWall']['fillOpacity']})", text)
        self.assertLess(CASES["irradianceWall"]["fillOpacity"], 1.0)

    def test_shade_wall_flush_with_floor_outer(self):
        text = SOURCE.read_text(encoding="utf-8")
        for needle in CASES["shadeFacade"]["required"]:
            self.assertIn(needle, text)
        self.assertNotIn("slab_left, room_end_x = lintel.get_right()", text)
        self.assertNotIn("inward=-1))", _beat5(text))


class ShadeWindowSectionTest(unittest.TestCase):
    def test_facade_and_slab_share_realistic_thickness(self):
        case = CASES["shadeFacade"]
        body = _beat5(SOURCE.read_text(encoding="utf-8"))
        self.assertIn(f"facade_t, t = {case['facadeThickness']}, {case['slabThickness']:.2f}", body)
        self.assertLessEqual(
            case["facadeThickness"] / case["slabThickness"],
            case["maxFacadeToSlabRatio"],
        )
        for needle in case["required"]:
            self.assertIn(needle, body)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, body)
        for needle in CASES["shadeWindow"]["forbidden"]:
            self.assertNotIn(needle, body)

    def test_parapet_sits_on_floor_like_room_section(self):
        """Language-agnostic: parapet bottom = floor top; floor runs under the outer leaf."""
        import importlib

        from manim import Rectangle

        case = CASES["shadeFacade"]
        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        facade_t = case["facadeThickness"]
        t = case["slabThickness"]
        glass_out = case["glassOut"]
        wall_cx = glass_out + facade_t / 2
        room_end_x = -0.7
        floor_y = case["floorY"]
        wall_bottom = case["wallBottom"]
        sill = visuals.section_material(
            Rectangle(width=facade_t, height=wall_bottom - floor_y)
        ).move_to([wall_cx, (floor_y + wall_bottom) / 2, 0])
        floor = visuals.section_material(
            Rectangle(width=room_end_x + t - glass_out, height=t)
        ).move_to([(glass_out + room_end_x + t) / 2, floor_y - t / 2, 0])
        ref = visuals.room_section(
            [0.0, 0.0, 0.0], w=3.0, h=2.5, wall=facade_t, slab=t, window=(0.22, 0.88)
        )
        self.assertAlmostEqual(sill.get_bottom()[1], floor.get_top()[1], places=9)
        self.assertAlmostEqual(sill.get_bottom()[1], floor_y, places=9)
        self.assertLessEqual(floor.get_left()[0], sill.get_left()[0] + 1e-9)
        self.assertAlmostEqual(ref["wall_lo"].get_bottom()[1], ref["y_f"], places=9)
        self.assertAlmostEqual(ref["floor"].get_top()[1], ref["y_f"], places=9)

    def test_outer_leaf_sash_spans_the_full_wall_thickness(self):
        visuals = __import__("importlib").import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        for wall in CASES["shadeWindow"]["fullWidthWalls"]:
            with self.subTest(wall=wall):
                window = visuals.window_glyph(0.0, -1.0, 1.0, wall=wall, depth=1.2, inward=1)
                xs = [vertex[0] for vertex in window["sash"][0].get_vertices()]
                self.assertAlmostEqual(max(xs) - min(xs), wall, places=6)
                self.assertAlmostEqual(min(xs), -wall / 2, places=6)

    def test_raffstore_matches_fundamentals_glyph(self):
        """🪟 Verschattung drops the shared Raffstore — not the wall-inclusive staffage cast."""
        body = _beat5(SOURCE.read_text(encoding="utf-8"))
        case = CASES["shadeRaffstore"]
        for needle in case["required"]:
            self.assertIn(needle, body)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, body)
        visuals = __import__("importlib").import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        glyph = visuals.raffstore_glyph(-1.0, 1.2, -0.8)
        metre = glyph["metre"]
        chords = [float(__import__("numpy").linalg.norm(inner - outer)) for outer, inner in glyph["slats"]]
        self.assertTrue(all(abs(c - visuals.RAFFSTORE_LAMELLA_M * metre) < 1e-9 for c in chords))
        self.assertAlmostEqual(glyph["ys"][0] - glyph["ys"][1], visuals.RAFFSTORE_PITCH_M * metre, places=6)
        self.assertAlmostEqual(glyph["head"].height, visuals.RAFFSTORE_HEAD_M[1] * metre)
        self.assertAlmostEqual(glyph["angle"], visuals.RAFFSTORE_SLAT_ANGLE)




class HauptOverlapTest(unittest.TestCase):
    def test_token_ghosts_are_removed_and_mass_panel_is_banded(self):
        case = CASES["hauptOverlap"]
        text = SOURCE.read_text(encoding="utf-8")
        start = text.index(f"class {case['sceneClass']}")
        end = text.find("\nclass ", start + 1)
        if end < 0:
            end = text.find("\n#endregion", start + 1)
        body = text[start:] if end < 0 else text[start:end]
        for needle in case["required"]:
            self.assertIn(needle, body)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, body)

    def test_wipe_zeros_math_text_leaves_like_manim_text(self):
        """Language-agnostic: `_wipe` must match Manim leaf opacity after an explicit zeroing."""
        import importlib

        case = CASES["hauptOverlap"]
        solar = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.☀️solar-gains.🐍️"
        )
        visuals = importlib.import_module(
            "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
        )
        from manim import Text, VGroup

        class _StubScene:
            def __init__(self):
                self.mobjects = []

            def remove(self, *mobs):
                for mob in mobs:
                    if mob in self.mobjects:
                        self.mobjects.remove(mob)

        glyphs = VGroup(*[
            visuals.math_text(src, font_size=36, color="#FFD166")
            for src in case["wipeSymbols"]
        ])
        scene = _StubScene()
        scene.mobjects.append(glyphs)
        solar._wipe(scene, glyphs)

        ref = Text("ref", font_size=36)
        for leaf in ref.family_members_with_points():
            leaf.set_fill(opacity=0)
            leaf.set_stroke(opacity=0)
            leaf.set_opacity(0)
        ref_opacity = min(leaf.get_fill_opacity() for leaf in ref.family_members_with_points())
        leaf_ops = [leaf.get_fill_opacity() for leaf in glyphs.family_members_with_points()]
        self.assertTrue(leaf_ops)
        self.assertTrue(all(op == case["wipeLeafOpacity"] for op in leaf_ops))
        self.assertEqual(ref_opacity, case["wipeLeafOpacity"])
        self.assertNotIn(glyphs, scene.mobjects)


class SolarPhysicsTest(unittest.TestCase):
    """🔬 Numbers the revised solar scenes draw, cross-checked with numpy."""

    @classmethod
    def setUpClass(cls):
        import importlib

        cls.solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.☀️solar-gains.🐍️")

    def test_loss_arrows_follow_u_a_delta_theta(self):
        import numpy as np

        case = CASES["physics"]
        for key, watts in case["lossW"].items():
            self.assertAlmostEqual(self.solar.LOSS_W[key], watts, places=1)
        self.assertAlmostEqual(float(np.sum(list(self.solar.LOSS_W.values()))), case["lossTotalW"], places=1)
        self.assertEqual(round(case["lossTotalW"], -2), case["phiTRounded"])
        radii = [self.solar._loss_radius(w) for w in self.solar.LOSS_W.values()]
        order = np.argsort(list(self.solar.LOSS_W.values()))
        self.assertTrue(np.all(np.diff(np.array(radii)[order]) > 0))

    def test_glass_split_sums_to_one_and_gives_g(self):
        case = CASES["physics"]["glass"]
        shares = [self.solar.SHARE_R, self.solar.SHARE_OUT, self.solar.SHARE_IN, self.solar.SHARE_T]
        self.assertEqual(shares, case["shares"])
        self.assertAlmostEqual(sum(shares), 1.0)
        self.assertAlmostEqual(self.solar.SHARE_T + self.solar.SHARE_IN, case["gPerp"])

    def test_refraction_obeys_snells_law(self):
        import numpy as np

        case = CASES["physics"]["glass"]
        incoming = np.array([np.sqrt(1 - case["incidenceSin"] ** 2), -case["incidenceSin"], 0.0])
        bent = self.solar._refract(incoming, case["index"])
        self.assertAlmostEqual(abs(bent[1]), case["incidenceSin"] / case["index"])
        self.assertAlmostEqual(abs(bent[1]), case["refractedSin"], places=6)
        self.assertAlmostEqual(float(np.linalg.norm(bent)), 1.0)
        path = self.solar._glass_path(np.zeros(3), incoming, [0.2, 1.0, 1.2])
        outgoing = path[-1] - path[-2]
        self.assertAlmostEqual(float(outgoing[1] / outgoing[0]), float(bent[1] / bent[0]))
        self.assertGreater(path[-1][0], path[0][0])

    def test_frame_factor_gives_the_glass_area(self):
        import numpy as np

        case = CASES["physics"]["frame"]
        glass = (case["windowW"] - 2 * self.solar.FRAME_FACE) * (case["windowH"] - 2 * self.solar.FRAME_FACE)
        np.testing.assert_allclose(glass, case["glassAreaM2"], rtol=1e-3)
        np.testing.assert_allclose(glass / (case["windowW"] * case["windowH"]), case["ff"], rtol=1e-3)

    def test_canopy_depth_gives_the_winter_shading_factor(self):
        import numpy as np

        case = CASES["physics"]["canopy"]
        np.testing.assert_allclose(self.solar.AWNING_DEPTH, case["awningDepthM"], rtol=1e-3)
        lost = self.solar.AWNING_DEPTH * np.tan(np.radians(case["elevationDeg"]))
        np.testing.assert_allclose(1 - lost / case["windowH"], case["fsWinter"], rtol=1e-3)

    def test_waterfall_levels_are_the_running_product(self):
        import numpy as np

        case = CASES["physics"]["waterfall"]
        levels = case["opening"] * np.concatenate([[1.0], np.cumprod(case["factors"])])
        np.testing.assert_allclose(levels, case["levels"])
        self.assertAlmostEqual(self.solar.PHI_SOLAR, case["levels"][-1], places=0)

    def test_sun_has_corona_and_ray_ticks(self):
        sun = self.solar._sun([0.0, 0.0, 0.0])
        self.assertEqual(len(sun.ticks), CASES["physics"]["sunTicks"])
        self.assertGreater(sun.halo.width, sun.disc.width)

    def test_sun_rays_fade_in_from_the_sun(self):
        import numpy as np

        for direction in CASES["sunRay"]["directions"]:
            heading = np.array([*direction, 0.0]) / np.linalg.norm(direction)
            ray = self.solar._soft_ray(np.zeros(3), 2.0 * heading)
            np.testing.assert_allclose(ray.get_sheen_direction(), heading, atol=1e-9)
            self.assertEqual(float(ray.get_stroke_opacities()[0]), 0.0)

    def test_no_ray_lands_inside_the_wall(self):
        import numpy as np

        case = CASES["sill"]
        geo = self.solar._room_geo(case["x_w"], case["y_f"], case["s"])
        for elevation in case["elevationsDeg"]:
            for y in np.linspace(geo["y_s"], geo["y_t"], 40):
                land = self.solar._room_hit(np.array([geo["x_w"], y, 0.0]), elevation, geo)
                on_sill = abs(land[1] - geo["y_s"]) < 1e-9 and land[0] >= geo["x_w"] - geo["wall"] - 1e-9
                self.assertTrue(on_sill or land[0] <= geo["x_w"] - geo["wall"] + 1e-6, (elevation, y, land))

    def test_factor_section_draws_every_factor(self):
        import numpy as np

        case = CASES["factorSection"]
        scene = self.solar._factor_section()
        self.assertEqual(sorted(scene["mark"]), sorted(case["factors"]))
        self.assertEqual(sorted(scene["spot"]), sorted(case["factors"]))
        for start, stop, land in scene["paths"]:
            for a, b in ((start, stop), (stop, land)):
                self.assertAlmostEqual(np.degrees(np.arctan2(a[1] - b[1], b[0] - a[0])), case["elevationDeg"], places=6)
        x_i, x_b, y_f, y_c = scene["room"]
        for _start, _stop, land in scene["paths"]:
            self.assertGreater(land[0], x_i)
            self.assertLessEqual(land[0], x_b + 1e-6)
        group = scene["group"]
        self.assertLess(float(group.get_right()[0]), case["columnsLeft"])
        self.assertGreaterEqual(float(group.get_left()[0]), case["frameLeft"])
        self.assertLess(float(group.get_top()[1]), case["formulaBottom"])
        self.assertGreater(float(group.get_bottom()[1]), case["captionTop"])
        blind = scene["blind"]
        self.assertLess(float(blind["head"].get_top()[1] - blind["rail"].get_bottom()[1]), case["raisedOverWindow"] * self.solar.WIN_H * self.solar.B8_S)
        for key, spot in scene["spot"].items():
            distance = min(float(np.linalg.norm(np.cross(b - a, a - spot)) / np.linalg.norm(b - a)) for a, b, _c in scene["paths"]
                           if min(a[0], b[0]) - 0.2 < spot[0] < max(a[0], b[0]) + 0.2) if any(min(a[0], b[0]) - 0.2 < spot[0] < max(a[0], b[0]) + 0.2 for a, b, _c in scene["paths"]) else 9.0
            self.assertGreater(distance, 0.2, key)

    def test_room_temperature_matches_an_ode_solver(self):
        import numpy as np
        from scipy.integrate import solve_ivp

        case, solar = CASES["roomDay"], self.solar
        curves = {}
        for name, capacity in solar.DAY_CAPACITY.items():
            rise, set_ = solar.DAY_SUN

            def slope(t, y, capacity=capacity):
                h = t % 24.0
                sun = solar.DAY_WINDOWS * solar.PHI_SOLAR * np.sin(np.pi * (h - rise) / (set_ - rise)) if rise < h < set_ else 0.0
                return [(sun - solar.DAY_LOSS_W_K * y[0]) / capacity]

            hours, theta = solar._day_temperature(capacity)
            solution = solve_ivp(slope, (0.0, 24.0 * 20), [0.0], t_eval=24.0 * 19 + hours[:-1], max_step=0.1, rtol=1e-7)
            np.testing.assert_allclose(theta[:-1], solar._example.THETA_I_WINTER_C + solution.y[0], atol=case["toleranceK"])
            curves[name] = theta
        light, heavy = curves["light"], curves["heavy"]
        self.assertLess(np.ptp(heavy), 0.5 * np.ptp(light))
        self.assertGreaterEqual(int(np.argmax(heavy)), int(np.argmax(light)))
        night = int(np.argmin(np.abs(hours - case["nightHour"])))
        self.assertGreater(heavy[night], light[night])
        self.assertGreater(light.max(), solar.TOO_WARM_C)
        self.assertLess(heavy.max(), solar.TOO_WARM_C)

    def test_stored_heat_of_the_floor(self):
        import numpy as np

        case, solar = CASES["storage"], self.solar
        mass = float(np.prod([solar.SLAB_L, solar.SLAB_B, solar.SLAB_D, solar.RHO_BETON]))
        self.assertAlmostEqual(mass, case["massKg"], places=6)
        self.assertAlmostEqual(mass * solar.C_BETON * solar.DT_SLAB / 1e6, case["heatMJ"], places=6)
        self.assertEqual(solar.SLAB_D, case["activeDepthM"])
        self.assertEqual(round(case["heatMJ"] / 3.6, 1), case["shownKwh"])

    def test_storing_layer_is_drawn_at_its_true_depth_under_the_floor(self):
        scene, depth = self.solar._factor_section(), CASES["storage"]["activeDepthM"]
        x0, x1, y0, y1 = scene["storing"]
        self.assertAlmostEqual((y1 - y0) / self.solar.B8_S, depth, places=6)
        self.assertAlmostEqual(y1, scene["slab"][3], places=6)
        self.assertGreater(y0, scene["slab"][2])
        self.assertEqual((x0, x1), scene["room"][:2])

    def test_every_beat_is_defined(self):
        for name in CASES["physics"]["beats"]:
            self.assertTrue(hasattr(self.solar, name), name)


if __name__ == "__main__":
    unittest.main()
