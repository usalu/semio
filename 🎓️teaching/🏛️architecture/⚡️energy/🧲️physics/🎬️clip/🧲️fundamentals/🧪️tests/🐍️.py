"""🧪 Thermal-mass room keeps the outer-leaf casement for night ventilation."""

from __future__ import annotations

import importlib
import json
import math
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
CURRICULUM = Path(__file__).resolve().parents[4] / "🎬️clip" / "🔣️.json"


class ThermalMassWindowTest(unittest.TestCase):
    def test_beat6_reuses_outer_leaf_casement(self):
        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat6_ThermischeMasse")[1].split("class ")[0]
        self.assertIn(CASES["thermalMassWindow"]["reuse"], beat)
        self.assertIn(CASES["thermalMassWindow"]["wall"], beat)
        for needle in CASES["thermalMassWindow"]["forbid"]:
            self.assertNotIn(needle, beat)

    def test_vacuum_teardown_finishes_before_day_clause(self):
        """🧹 Kühlung excerpts day→lag; vacuum FadeOut must not sit inside day."""
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat6_ThermischeMasse")[1].split("class ")[0]
        case = CASES["coolingDayExcerpt"]
        room = beat.index(case["roomHold"])
        teardown = beat.index(case["vacuumTeardown"], room)
        day = beat.index(case["dayCaption"], teardown)
        self.assertLess(room, teardown)
        self.assertLess(teardown, day)
        curriculum = json.loads(CURRICULUM.read_text(encoding="utf-8"))
        cooling = next(video for video in curriculum["videos"] if video["id"] == "cooling")
        chapter = next(ch for ch in cooling["chapters"] if ch["scene"] == "Cooling_03_TransmissionHumidity")
        day_excerpt = next(
            segment for segment in chapter["segments"]
            if segment.get("scene") == "Beat6_ThermischeMasse"
            and segment.get("clauses", {}).get("first") == case["coolingFirst"]
        )
        self.assertEqual(day_excerpt["clauses"]["last"], case["coolingLast"])


    def test_view_fadeout_finishes_before_summer_clause(self):
        """☀️ Kühlung excerpts summer alone; ceiling/view FadeOut must not sit inside summer."""
        beat = SOURCE.read_text(encoding="utf-8").split("class Beat6_ThermischeMasse")[1].split("class ")[0]
        case = CASES["coolingSummerExcerpt"]
        view = beat.index(case["viewHold"])
        fade = beat.index(case["viewFadeOut"], view)
        summer = beat.index(case["summerCaption"], fade)
        self.assertLess(view, fade)
        self.assertLess(fade, summer)
        curriculum = json.loads(CURRICULUM.read_text(encoding="utf-8"))
        cooling = next(video for video in curriculum["videos"] if video["id"] == "cooling")
        chapter = next(ch for ch in cooling["chapters"] if ch["scene"] == "Cooling_03_TransmissionHumidity")
        summer_excerpt = next(
            segment for segment in chapter["segments"]
            if segment.get("scene") == "Beat6_ThermischeMasse"
            and segment.get("clauses", {}).get("first") == case["coolingFirst"]
        )
        self.assertEqual(summer_excerpt["clauses"]["last"], case["coolingLast"])


class KilowattHourSceneTest(unittest.TestCase):
    def beat(self):
        case = CASES["kilowattHourScene"]
        return case, SOURCE.read_text(encoding="utf-8").split(case["scene"])[1].split(case["next"])[0]

    def test_person_stands_beside_the_house_at_its_true_scale(self):
        case, beat = self.beat()
        self.assertIn(case["metreFromHouse"], beat)
        self.assertIn(case["personAtHouseScale"], beat)
        for needle in case["forbid"]:
            self.assertNotIn(needle, beat)

    def test_no_window_detail_callout_beside_the_house(self):
        source = SOURCE.read_text(encoding="utf-8")
        for needle in CASES["kilowattHourScene"]["noDetailCallout"]:
            self.assertNotIn(needle, source)

    def test_spoken_bubble_is_large_enough_to_read(self):
        case, beat = self.beat()
        self.assertIn(case["bubbleFont"], beat)
        self.assertIn(case["hFont"], beat)
        constants = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
        self.assertGreaterEqual(constants.FORMULA_FONT_SIZE / constants.BODY_FONT_SIZE, case["minBubbleFontToBody"])


CLIP = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🧲️physics.🎬️clip.🧲️fundamentals.🐍️")


class LivedInSceneTest(unittest.TestCase):
    """🛋️ Rooms are inhabited at true metres, rays stop on staffage, and detail zoom stays within the catalog's design scale."""

    def test_beam_hit_matches_a_marched_ray(self):
        for case in CASES["rayCases"]:
            with self.subTest(case["name"]):
                hit = CLIP._beam_hit(case["start"], case["direction"], case["floorY"], case["wallX"], case["boxes"])
                np.testing.assert_allclose(hit[:2], case["expected"], atol=1e-9)
                origin, step = np.array(case["start"], dtype=float), np.array(case["direction"], dtype=float)
                for along in np.linspace(0.0, 40.0, 400001):
                    point = origin + step * along
                    inside = any(x0 <= point[0] <= x1 and case["floorY"] <= point[1] <= top for x0, x1, top in case["boxes"])
                    if point[1] <= case["floorY"] or point[0] >= case["wallX"] or inside:
                        break
                np.testing.assert_allclose(hit[:2], point, atol=2e-4)

    def test_seated_staffage_keeps_true_size_and_edge(self):
        spec = CASES["seatedStaffage"]
        for case in spec["cases"]:
            with self.subTest(case):
                station = CLIP._workstation(case["floorY"], case["edgeX"], case["metre"], side=case["side"])
                width = spec["workstationWidthM"] * case["metre"]
                span = (case["edgeX"] - width, case["edgeX"]) if case["side"] > 0 else (case["edgeX"], case["edgeX"] + width)
                self.assertAlmostEqual(station["x0"], span[0], delta=0.06 * case["metre"])
                self.assertAlmostEqual(station["x1"], span[1], delta=0.06 * case["metre"])
                self.assertAlmostEqual(station["top"] - case["floorY"], spec["workstationTopM"] * case["metre"], places=6)
                group = station["group"]
                self.assertAlmostEqual(group.get_top()[1], station["top"], delta=spec["tolerance"] * case["metre"] + 0.03)
                self.assertAlmostEqual(group.get_bottom()[1], case["floorY"], delta=0.03)
                self.assertGreaterEqual(group.get_left()[0], span[0] - spec["tolerance"] * case["metre"] - 0.2 * case["metre"])
                self.assertLessEqual(group.get_right()[0], span[1] + spec["tolerance"] * case["metre"] + 0.2 * case["metre"])
                low, high = spec["seatedHeightM"]
                self.assertTrue(low <= (station["top"] - case["floorY"]) / case["metre"] <= high)

    def test_seated_casts_share_the_thermal_span_of_their_scene(self):
        manifest = json.loads((Path(__file__).resolve().parents[4] / "🏗️authoring" / "🎨️visuals" / "🧍️staffage" / "🔣️.json").read_text(encoding="utf-8"))["casts"]
        for table in (CLIP.WORKSTATION_CASTS, CLIP.READER_CASTS):
            for span, cast in table.items():
                with self.subTest(cast=cast):
                    self.assertEqual(manifest[cast]["thermalSpanK"], span)
                    self.assertEqual(manifest[cast]["view"], "thermal")

    def test_standing_person_is_a_real_adult(self):
        low, high = CASES["seatedStaffage"]["standingHeightM"]
        self.assertTrue(low <= CLIP.STANDING_PERSON_M <= high)

    def test_sunlight_lies_on_the_floor_and_stands_nowhere_in_mid_air(self):
        """🌞 Every lit point of the radiation room is on its floor, checked by marching each ray."""
        case = CASES["radiationRoom"]
        room = CLIP._room(np.array([*case["center"], 0.0]), w=case["w"], h=case["h"], window=tuple(case["window"]))
        direction = np.array([*case["direction"], 0.0]) / np.linalg.norm(case["direction"])
        for y in np.linspace(*CLIP._glass_band(room["win_lo"], room["win_hi"], room["wall"], direction), case["count"]):
            start = np.array([room["glass_x"], y, 0.0])
            hit = CLIP._beam_hit(start, direction, room["y_f"], room["x_r"])
            marched = next(start + direction * step for step in np.linspace(0.0, 12.0, 120001) if (start + direction * step)[1] <= room["y_f"])
            np.testing.assert_allclose(hit, marched, atol=2e-4)
            self.assertLess(marched[0], room["x_r"])

    def test_winter_sun_stands_low_and_reaches_the_free_floor(self):
        """❄️ The winter rays keep the taught angle, pass the opening and end on the floor before the desk."""
        case = CASES["winterSun"]
        room = CLIP._room(np.array([*case["center"], 0.0]), w=case["w"], h=case["h"], slab=case["slab"], wall=case["wall"], window=tuple(case["window"]))
        heights, direction = CLIP._winter_hits(room, case["deskX"])
        self.assertAlmostEqual(math.degrees(math.atan2(-direction[1], direction[0])), case["degrees"], places=6)
        slope = math.tan(math.radians(case["degrees"]))
        for y in heights:
            self.assertLessEqual(y + slope * room["wall"] / 2, room["win_hi"])
            self.assertGreaterEqual(y - slope * room["wall"] / 2, room["win_lo"])
            self.assertLess(room["glass_x"] + (y - room["y_f"]) / slope, case["deskX"])

    def test_beats_use_the_lived_in_building_blocks(self):
        text = SOURCE.read_text(encoding="utf-8")
        for beat, needles in CASES["lifeLikeBeats"].items():
            body = text.split(f"class {beat}")[1].split("\nclass ")[0]
            for needle in needles:
                with self.subTest(beat=beat, needle=needle):
                    self.assertIn(needle, body)

    def test_window_detail_stays_within_design_zoom(self):
        zoom = CASES["detailZoom"]
        self.assertLessEqual(CLIP.KWH_SECTION_METRE, zoom["maxSectionMetre"])
        self.assertTrue(zoom["minSillM"] <= CLIP.KWH_SILL_M <= zoom["maxSillM"])


class PictureMatchesPhysicsTest(unittest.TestCase):
    """🔬 Values shown on screen against independent arithmetic: COP over outdoor temperature, cold single glazing, boiling water and sun rays through a wall."""

    @classmethod
    def setUpClass(cls):
        cls.module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🧲️physics.🎬️clip.🧲️fundamentals.🐍️")

    def test_cop_follows_the_inverse_temperature_lift(self):
        case = CASES["carnotCop"]
        for outdoor, cop in case["points"]:
            self.assertAlmostEqual(self.module._cop_at(outdoor), cop, delta=case["tolerance"])
        lifts = [self.module._cop_at(t) * (self.module.FLOW_WATER_C - t) for t, _cop in case["points"]]
        np.testing.assert_allclose(lifts, lifts[0])

    def test_single_glazing_is_as_cold_as_its_u_value_makes_it(self):
        case = CASES["coldGlass"]
        self.assertEqual(self.module.U_SINGLE_GLASS, case["uValue"])
        self.assertAlmostEqual(self.module._surface_inside(case["uValue"], case["insideC"], case["outsideC"]), case["surfaceC"], places=6)

    def test_pot_empties_only_while_the_latent_heat_flows(self):
        case = CASES["boilOff"]
        boil, latent = case["boilKj"], case["evaporateKj"]
        got = [self.module._water_left(q) for q in (0.0, boil, boil + latent / 2, boil + latent)]
        np.testing.assert_allclose(got, [1.0, 1.0, 0.5, 0.0], atol=1e-9)

    def test_sun_rays_pass_the_opening_without_crossing_lintel_or_parapet(self):
        case = CASES["glassRays"]
        x0, x1, lo, hi = case["opening"]
        middle, sun = (x0 + x1) / 2, np.array([*case["sun"], 0.0])
        aim = np.array([middle, (lo + hi) / 2, 0.0]) - sun
        heights = self.module._glass_hits(sun, lo, hi, x1 - x0, middle, case["count"])
        self.assertEqual(len(heights), case["count"])
        for y in heights:
            for x in (x0, x1):
                self.assertTrue(lo < y + (x - middle) * aim[1] / aim[0] < hi)
            hit = np.array([middle, y, 0.0])
            self.assertTrue(self.module._through_opening(hit - aim, hit + aim, case["opening"]))
        blocked = np.array([middle, lo + 0.001, 0.0])
        self.assertFalse(self.module._through_opening(blocked - aim, blocked + aim, case["opening"]))


if __name__ == "__main__":
    unittest.main()
