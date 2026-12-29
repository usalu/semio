"""🧪 Shared cooling-scene kit: parallel sun beams, blinds that lower at real size, ground sections, heat haze and house air."""

from __future__ import annotations

import importlib
import json
import unittest
from pathlib import Path

import numpy as np
from scipy.spatial import ConvexHull

VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️cooling_kit.json").read_text(encoding="utf-8"))


def detailed(scale):
    return VISUALS.detail_house_windows(VISUALS.house_section(np.array([0.0, 0.0, 0.0]), scale=scale))


class SunBeamsTest(unittest.TestCase):
    def test_every_ray_has_the_given_elevation_and_lands_on_its_floor(self):
        for scale in CASES["houseScales"]:
            house = detailed(scale)
            for elevation in CASES["elevations"]:
                for per_window in CASES["perWindow"]:
                    with self.subTest(scale=scale, elevation=elevation, per_window=per_window):
                        beams = VISUALS.sun_beams(house, elevation, per_window=per_window, reach=CASES["reach"])
                        self.assertEqual(len(beams["paths"]), 2 * per_window)
                        for index, (start, hit, land) in enumerate(beams["paths"]):
                            vector = land - hit
                            self.assertAlmostEqual(float(np.degrees(np.arctan2(-vector[1], vector[0]))), elevation, places=6)
                            self.assertAlmostEqual(hit[0], house["windows"][index // per_window]["outer"], places=9)
                            self.assertAlmostEqual(land[1], beams["floors"][index // per_window], places=9)
                            np.testing.assert_allclose((hit - start) / np.linalg.norm(hit - start), beams["dir"], atol=1e-9)

    def test_steeper_sun_lands_closer_to_the_window_wall(self):
        house = detailed(1.2)
        reach = {e: np.mean([p[2][0] - p[1][0] for p in VISUALS.sun_beams(house, e, per_window=2)["paths"]]) for e in CASES["elevations"]}
        ordered = [reach[e] for e in sorted(CASES["elevations"])]
        self.assertEqual(ordered, sorted(ordered, reverse=True))
        np.testing.assert_allclose(reach[20.0] / reach[52.0], np.tan(np.radians(52.0)) / np.tan(np.radians(20.0)), rtol=1e-6)

    def test_stopped_beams_end_on_the_blind_axis(self):
        house = detailed(1.2)
        beams = VISUALS.sun_beams(house, 38.0, per_window=3, reach=CASES["reach"])
        metre = VISUALS.room_metre(house["storey_height"])
        blinds = [VISUALS.window_blind(w, metre) for w in house["windows"]]
        stops = VISUALS.sun_beams_stopped(beams, blinds)
        self.assertEqual(len(stops), len(beams["paths"]))
        for index, ray in enumerate(stops):
            end = ray.get_end()
            self.assertAlmostEqual(end[0], blinds[index // 3]["head"].get_center()[0], places=6)
            self.assertLess(end[0], beams["paths"][index][1][0])

    def test_pulses_follow_the_ray_paths(self):
        beams = VISUALS.sun_beams(detailed(1.2), 38.0, per_window=2, reach=CASES["reach"])
        self.assertIsNotNone(VISUALS.sun_beams_pulses(beams, 3.2))


class BlindLoweringTest(unittest.TestCase):
    def test_blind_unrolls_at_real_size_and_ends_as_the_full_blind(self):
        house = detailed(1.2)
        metre = VISUALS.room_metre(house["storey_height"])
        blind = VISUALS.window_blind(house["windows"][0], metre)
        full = {"rail": blind["rail"].get_center().copy(), "ys": blind["ys"]}
        shown = []
        for fraction in CASES["blind"]["fractions"]:
            VISUALS.blind_lowering(blind, fraction)
            bodies = list(blind["group"])[4:-1]
            count = sum(1 for body in bodies if body.get_fill_opacity() > 0.5)
            shown.append(count)
            rail_y = float(blind["rail"].get_center()[1])
            expected = int(np.sum(np.asarray(full["ys"]) >= rail_y - 1e-9))
            self.assertEqual(count, expected)
        self.assertEqual(shown, sorted(shown))
        self.assertEqual(shown[0], 0)
        self.assertEqual(shown[-1], len(full["ys"]))
        np.testing.assert_allclose(blind["rail"].get_center(), full["rail"], atol=1e-9)
        points = np.array([p[:2] for part in blind["group"] for p in part.get_all_points()])
        hull_height = float(np.ptp(points[ConvexHull(points).vertices][:, 1]))
        self.assertAlmostEqual(hull_height, float(blind["group"].height), places=6)

    def test_rail_falls_monotonically_and_the_cord_follows(self):
        house = detailed(1.1)
        blind = VISUALS.window_blind(house["windows"][1], VISUALS.room_metre(house["storey_height"]))
        rails = []
        for fraction in CASES["blind"]["fractions"]:
            VISUALS.blind_lowering(blind, fraction)
            rails.append(float(blind["rail"].get_center()[1]))
            cord = blind["group"][0]
            self.assertAlmostEqual(float(cord.get_bottom()[1]), float(blind["rail"].get_top()[1]), places=6)
        self.assertEqual(rails, sorted(rails, reverse=True))

    def test_lower_blinds_animation_starts_raised(self):
        house = detailed(1.2)
        blinds = [VISUALS.window_blind(w, VISUALS.room_metre(house["storey_height"])) for w in house["windows"]]
        animation = VISUALS.lower_blinds(blinds, run_time=1.0)
        self.assertEqual(animation.run_time, 1.0)
        for blind in blinds:
            self.assertEqual(sum(1 for body in list(blind["group"])[4:-1] if body.get_fill_opacity() > 0.5), 0)


class GroundHazeAirTest(unittest.TestCase):
    def test_ground_lies_on_the_grade_line_and_winter_adds_snow(self):
        house = detailed(1.2)
        grade = float(house["floor"].get_bottom()[1])
        summer, winter = VISUALS.house_ground(house, summer=True), VISUALS.house_ground(house, summer=False)
        for ground in (summer, winter):
            self.assertAlmostEqual(float(ground[1].get_start()[1]), grade, delta=CASES["ground"]["tolerance"])
            self.assertAlmostEqual(float(ground[0].get_top()[1]), grade, delta=CASES["ground"]["tolerance"])
            self.assertAlmostEqual(float(ground[0].height), CASES["ground"]["depth"], delta=CASES["ground"]["tolerance"])
        self.assertGreater(len(winter), len(summer))
        for piece in list(winter)[3:]:
            self.assertGreaterEqual(float(piece.get_bottom()[1]), grade - 1e-9)

    def test_winter_snow_stays_outside_the_house_footprint(self):
        house = detailed(1.2)
        for piece in list(VISUALS.house_ground(house, summer=False))[3:-1]:
            left, right = float(piece.get_left()[0]), float(piece.get_right()[0])
            self.assertTrue(right <= house["bottom_left"][0] + 1e-9 or left >= house["bottom_right"][0] - 1e-9)

    def test_heat_haze_waves_move_with_the_updater_and_stay_near_their_base(self):
        house = detailed(1.2)
        haze = VISUALS.heat_haze(house, left=-6.0, right=-4.0)
        before = [m.points.copy() for m in haze]
        haze.update(0.4)
        moved = [not np.allclose(a, m.points) for a, m in zip(before, haze)]
        self.assertTrue(all(moved))
        for mob in list(haze)[:2]:
            self.assertLess(float(np.ptp(mob.points[:, 1])), 0.12)

    def test_house_air_fills_the_interior_and_starts_transparent(self):
        house = detailed(1.2)
        air = VISUALS.house_air(house)
        self.assertEqual(air.get_fill_opacity(), 0.0)
        self.assertGreaterEqual(float(air.get_left()[0]), house["bottom_left"][0] - 1e-9)
        self.assertLessEqual(float(air.get_right()[0]), house["bottom_right"][0] + 1e-9)
        self.assertLess(float(air.get_top()[1]), float(house["roof_peak"][1]))
        self.assertAlmostEqual(float(air.get_bottom()[1]), float(house["bottom_left"][1]) + 0.02, delta=CASES["air"]["tolerance"])

    def test_house_interior_reaches_the_roof_underside_everywhere(self):
        """🌡️ The tint polygon ends on the underside of the drawn roof at every x between the inner wall faces, so no dark wedge stays under the eaves."""
        house = detailed(1.2)
        air = VISUALS.house_interior(house)
        self.assertEqual(air.get_fill_opacity(), 0.0)
        roof = house["roof"][0].get_vertices()[:6]
        lower = roof[np.argsort(roof[3:, 0]) + 3]
        top = air.get_vertices()[1:4]
        xs = np.linspace(house["x_l"], house["x_r"], 25)
        np.testing.assert_allclose(np.interp(xs, top[:, 0], top[:, 1]), np.interp(xs, lower[:, 0], lower[:, 1]), atol=1e-6)

    def test_sun_corona_has_halo_ticks_and_disc(self):
        sun = VISUALS.sun_corona(np.array([1.0, 2.0, 0.0]), scale=0.5, ticks=12)
        self.assertEqual(len(sun.ticks), 12)
        self.assertEqual(len(sun.halo), 3)
        np.testing.assert_allclose(sun.disc.get_center(), [1.0, 2.0, 0.0], atol=1e-9)
        self.assertGreater(float(sun.halo[-1].width), float(sun.disc.width))


if __name__ == "__main__":
    unittest.main()
