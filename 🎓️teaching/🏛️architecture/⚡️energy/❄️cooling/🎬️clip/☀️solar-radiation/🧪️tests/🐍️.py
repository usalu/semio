"""🧪 Kühlung solar scenes aim rays and the frame factor box at the outer sash."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
CURRICULUM = Path(__file__).resolve().parents[4] / "🎬️clip" / "🔣️.json"


class CoolingSolarWindowTest(unittest.TestCase):
    def test_house_uses_detailed_outer_leaf_casements(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["casements"]["required"], text)

    def test_house_and_room_rays_use_outer_leaf(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["houseRays"]["required"], text)
        self.assertNotIn(CASES["houseRays"]["forbid"], text)
        self.assertIn(CASES["roomRays"]["required"], text)
        self.assertNotIn(CASES["roomRays"]["forbid"], text)

    def test_frame_factor_hugs_outer_sash(self):
        text = SOURCE.read_text(encoding="utf-8")
        self.assertIn(CASES["frame"]["required"], text)
        self.assertNotIn(CASES["frame"]["forbid"], text)

    def test_electromagnetic_intro_keeps_straight_sun_rays(self):
        """☀️ EM caption stays; no sine-wave overlay among the house rays."""
        text = SOURCE.read_text(encoding="utf-8")
        beat = text.split("class Beat1_SolarIrradiance")[1].split("class ")[0]
        case = CASES["straightRays"]
        self.assertIn(case["keepLabel"], beat)
        for needle in case["forbid"]:
            self.assertNotIn(needle, beat)

    def test_cooling_solar_chapter_is_complete_without_heating_midcuts(self):
        """🎬 Cooling_04 keeps only native beats; Beat5 finishes every factor readout."""
        case = CASES["solarChapter"]
        curriculum = json.loads(CURRICULUM.read_text(encoding="utf-8"))
        cooling = next(video for video in curriculum["videos"] if video["id"] == "cooling")
        chapter = next(ch for ch in cooling["chapters"] if ch["scene"] == "Cooling_04_SolarRadiation")
        scenes = [segment["scene"] for segment in chapter["segments"]]
        self.assertEqual(scenes, case["scenes"])
        for name in case["forbidHeatingExcerpts"]:
            self.assertNotIn(name, scenes)
        beat5 = SOURCE.read_text(encoding="utf-8").split("class Beat5_SolarCoolingLoad")[1]
        self.assertNotIn(case["forbidWinMidY"], beat5)
        self.assertIn(case["gReadout"], beat5)
        self.assertIn(case["coolingNativeIntro"], beat5)

    def test_fc_hangs_the_blind_on_the_outer_face_at_the_room_metre(self):
        """🪟 F_C drops the shared window blind at the room metre: real lamellae, head box on the lintel, outside the wall — never stretched to the window."""
        import importlib

        import numpy as np

        beat5 = SOURCE.read_text(encoding="utf-8").split("class Beat5_SolarCoolingLoad")[1]
        case = CASES["raffstore"]
        for needle in case["required"]:
            self.assertIn(needle, beat5)
        for needle in case["forbidden"]:
            self.assertNotIn(needle, beat5)
        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        geometry = case["room"]
        room = visuals.real_room_section(np.array([*geometry["center"], 0.0]), w=geometry["w"], h=geometry["h"], window=tuple(geometry["window"]))
        metre = visuals.room_metre(room["h"])
        glyph = visuals.window_blind(room["windows"][0], metre)
        self.assertAlmostEqual(glyph["ys"][0] - glyph["ys"][1], case["pitch_m"] * metre, places=6)
        chord = float(np.linalg.norm(glyph["slats"][0][1] - glyph["slats"][0][0]))
        self.assertAlmostEqual(chord, case["lamella_m"] * metre)
        window = room["windows"][0]
        self.assertAlmostEqual(glyph["group"].get_top()[1], room["win_hi"] + case["headM"] * metre, places=6)
        self.assertAlmostEqual(glyph["group"].get_bottom()[1], room["win_lo"] - case["railDropM"] * metre, places=6)
        self.assertLess(glyph["group"].get_right()[0], window["outer"])

    def test_room_is_inhabited_by_a_worker_at_true_scale_clear_of_the_window(self):
        """🧍 The F_C room has a seated worker with desk: 1.1-1.5 m tall at the room metre, standing on the floor right of the window."""
        import importlib

        import numpy as np

        beat5 = SOURCE.read_text(encoding="utf-8").split("class Beat5_SolarCoolingLoad")[1]
        self.assertIn('furnish("cooling-internal-gains-seated-worker", metre, room["y_f"]', beat5)
        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        case = CASES["raffstore"]
        geometry = case["room"]
        room = visuals.real_room_section(np.array([*geometry["center"], 0.0]), w=geometry["w"], h=geometry["h"], window=tuple(geometry["window"]))
        metre = visuals.room_metre(room["h"])
        worker = visuals.furnish("cooling-internal-gains-seated-worker", metre, room["y_f"], left=room["x_l"] + 1.2 * metre)
        self.assertTrue(case["workerMinM"] <= worker.height / metre <= case["workerMaxM"])
        self.assertAlmostEqual(worker.get_bottom()[1], room["y_f"], delta=0.05 * metre)
        self.assertAlmostEqual(worker.get_left()[0], room["x_l"] + 1.2 * metre, places=6)

    def test_solar_beats_hold_each_clause_at_reading_pace(self):
        """⏱️ Each caption gets its own hold; day-path and factors are not rushed under one line."""
        import importlib
        import os
        import re

        os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "de")
        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")

        text = SOURCE.read_text(encoding="utf-8")
        beat1 = text.split("class Beat1_SolarIrradiance")[1].split("class ")[0]
        beat5 = text.split("class Beat5_SolarCoolingLoad")[1]
        pace = CASES["pacing"]
        for key in pace["beat1Holds"]:
            self.assertIn(f'hold_for(self, self.NARRATION, "{key}"', beat1)
        self.assertIn(pace["beat1ChartDuring"], beat1)
        self.assertIn(pace["beat1Settle"], beat1)
        for key in pace["beat5Holds"]:
            self.assertIn(f'hold_for(self, self.NARRATION, "{key}"', beat5)
        self.assertIn(pace["beat5Settle"], beat5)
        self.assertNotIn(pace["forbidRushedResult"], beat5)

        found = re.findall(
            r'\(\s*"([^"]+)"\s*,\s*\n\s*r?"((?:[^"\\]|\\.)*)"\s*,\s*\n\s*r?"((?:[^"\\]|\\.)*)"\s*,?\s*\)',
            beat5.split("NARRATION = [", 1)[1].split("\n    ]", 1)[0],
            flags=re.S,
        )
        self.assertEqual([key for key, _, _ in found], pace["beat5Holds"])
        for key, en, de in found:
            seconds = visuals.subtitle_read_seconds([(key, en, de)], key)
            self.assertGreaterEqual(seconds, visuals.SUBTITLE_MIN_SECONDS)


class SolarGeometryTest(unittest.TestCase):
    """📐 Beat 5 room, Beat 1 house beams, the cascade numbers and the spectrum split against independent arithmetic."""

    @classmethod
    def setUpClass(cls):
        import importlib

        cls.solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️")
        cls.visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")

    def test_summer_room_window_and_sun(self):
        import numpy as np

        case = CASES["summerRoom"]
        built = self.solar.summer_room()
        room, metre, window = built["room"], built["metre"], built["window"]
        self.assertAlmostEqual(metre, case["metre"], places=6)
        self.assertAlmostEqual((room["win_hi"] - room["win_lo"]) / metre, case["windowHM"], places=6)
        self.assertAlmostEqual((room["win_lo"] - room["y_f"]) / metre, case["sillM"], places=6)
        self.assertTrue(case["elevationDeg"][0] <= built["elevation"] <= case["elevationDeg"][1])
        sun = self.solar.SUN_ROOM
        mid = np.array([window["outer"], (room["win_lo"] + room["win_hi"]) / 2, 0.0])
        self.assertAlmostEqual(built["elevation"], float(np.degrees(np.arctan2(sun[1] - mid[1], mid[0] - sun[0]))), places=6)

    def test_sun_patch_lies_between_window_and_worker(self):
        import numpy as np

        built = self.solar.summer_room()
        room, metre, aim = built["room"], built["metre"], built["direction"]
        near, far = self.solar.floor_patch_m(built)
        cot = 1.0 / np.tan(np.radians(built["elevation"]))
        wall, margin = built["window"]["wall"] / metre, CASES["summerRoom"]["rayMarginM"] / metre
        sill, head = CASES["summerRoom"]["sillM"], CASES["summerRoom"]["sillM"] + CASES["summerRoom"]["windowHM"]
        self.assertAlmostEqual(near, (sill + margin) * cot, places=6)
        self.assertAlmostEqual(far, (head - margin) * cot - wall, places=6)
        worker = self.visuals.furnish("cooling-internal-gains-seated-worker", metre, room["y_f"], left=room["x_l"] + self.solar.WORKER_INSET_M * metre)
        inner = built["window"]["outer"] + built["window"]["wall"]
        self.assertGreater((worker.get_left()[0] - inner) / metre, far + CASES["summerRoom"]["workerClearM"])

    def test_cascade_is_the_running_product_and_ends_in_the_design_load(self):
        import numpy as np

        case = CASES["cascade"]
        example = self.solar.solar_cooling_example()
        levels = self.solar.cascade_levels(example)
        np.testing.assert_allclose(levels, np.cumprod([case["areaM2"], case["glassShare"], case["blind"], case["gPerp"]]), rtol=1e-9)
        np.testing.assert_allclose(levels, case["levelsM2"], rtol=1e-6)
        self.assertAlmostEqual(levels[-1] * case["irradianceWM2"], case["loadW"], places=3)
        self.assertEqual(round(levels[-1] * case["irradianceWM2"]), round(example["load"]))

    def test_spectrum_shares_match_integrated_planck_law(self):
        import numpy as np
        from scipy import constants, integrate

        case = CASES["bands"]
        shares = self.solar.solar_band_shares(case["temperatureK"])
        self.assertAlmostEqual(sum(shares), 1.0, places=9)

        def planck(lam_um):
            lam = lam_um * 1e-6
            return lam ** -5 / np.expm1(constants.h * constants.c / (lam * constants.k * case["temperatureK"]))

        total = integrate.quad(planck, 0.02, 200.0, limit=400, points=[0.4, 0.75, 1.0, 3.0])[0]
        low = integrate.quad(planck, 0.02, case["edgesUm"][0], limit=200)[0] / total
        mid = integrate.quad(planck, case["edgesUm"][0], case["edgesUm"][1], limit=200)[0] / total
        for got, expected in zip(shares, (low, mid, 1.0 - low - mid)):
            self.assertAlmostEqual(got, expected, delta=case["tolerance"])
        for got, name in zip(shares, ("uv", "visible", "infrared")):
            self.assertAlmostEqual(got, case[name], delta=case["tolerance"])

    def test_house_beams_are_parallel_and_hit_their_surfaces(self):
        import numpy as np

        case = CASES["beams"]
        house = self.visuals.house_section(self.solar.HOUSE_CENTER, scale=self.solar.HOUSE_SCALE)
        beams = self.solar.house_beams(house, self.solar.SUN_HOUSE)
        kinds = [b["kind"] for b in beams["rays"]]
        self.assertEqual((len(kinds), kinds.count("roof"), kinds.count("wall")), (case["count"], case["roof"], case["wall"]))
        self.assertEqual(sum(1 for b in beams["rays"] if b["land"] is not None), case["window"])
        aim = beams["direction"]
        self.assertTrue(case["elevationDeg"][0] <= np.degrees(np.arcsin(-aim[1])) <= case["elevationDeg"][1])
        for ray in beams["rays"]:
            along = ray["hit"] - ray["start"]
            self.assertLess(abs(along[0] * aim[1] - along[1] * aim[0]), case["collinearTol"])
            self.assertGreater(float(np.dot(along, aim)), 0.0)
            if ray["land"] is not None:
                self.assertLess(abs((ray["land"] - ray["enter"])[0] * aim[1] - (ray["land"] - ray["enter"])[1] * aim[0]), case["collinearTol"])
                self.assertGreater(ray["land"][0], ray["enter"][0])
        eave, peak = house["eave_left"], house["roof_peak"]
        for ray in (b for b in beams["rays"] if b["kind"] == "roof"):
            cross = (peak - eave)[0] * (ray["hit"] - eave)[1] - (peak - eave)[1] * (ray["hit"] - eave)[0]
            self.assertAlmostEqual(float(cross), 0.0, places=9)


class SolarTextCollisionTest(unittest.TestCase):
    """🔤 No text of Beat 1 or Beat 5 overlaps other text, leaves the frame, enters the formula or caption zone or has a plain line through it — measured with the bounding boxes of the layout guard at the end of every animation."""

    @classmethod
    def collisions(cls, class_name: str) -> list[str]:
        import importlib

        return cls._run(importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️"), class_name)

    @staticmethod
    def _run(module, class_name: str) -> list[str]:
        import importlib
        import tempfile

        from manim import tempconfig

        visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
        rules = CASES["layout"]
        found: list[str] = []

        def collect(scene, label=""):
            for issue in visuals.layout_conflicts(scene):
                second = issue.split(" × ")[-1]
                if issue.startswith(tuple(rules["blockingPrefixes"])) and not second.startswith(tuple(rules["ignoreSecond"])):
                    found.append(f"{class_name}: {issue}")
            return []

        original = visuals.check_layout
        visuals.check_layout = collect
        visuals._install_play_probe()
        try:
            with tempfile.TemporaryDirectory() as media, tempconfig({"quality": "low_quality", "frame_rate": 6, "write_to_movie": False, "dry_run": True,
                                                                     "media_dir": media, "disable_caching": True, "verbosity": "ERROR", "progress_bar": "none"}):
                getattr(module, class_name)().render()
        finally:
            visuals.check_layout = original
        return sorted(set(found))

    def test_the_harness_flags_overlapping_text(self):
        import importlib
        import sys
        import types

        from manim import Scene, Text

        module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️")

        class Overlap(Scene):
            def construct(self):
                self.add(Text("Fenster", font_size=24), Text("Fenster", font_size=24).shift(0.05 * module.UP))
                self.play(module.FadeIn(Text("x")), run_time=0.1)

        holder = types.ModuleType("overlap_probe")
        holder.Overlap = Overlap
        self.assertTrue(any(issue.startswith("Overlap: overlap") for issue in self._run(holder, "Overlap")))

    def test_beat1_has_no_text_collisions(self):
        self.assertEqual(self.collisions("Beat1_SolarIrradiance"), [])

    def test_beat5_has_no_text_collisions(self):
        self.assertEqual(self.collisions("Beat5_SolarCoolingLoad"), [])


class SolarDayCurveTest(unittest.TestCase):
    """🌞 The orientation curves follow one smooth sun path: south rises to noon and falls after it, the roof peaks at the design value."""

    def test_curves_rise_and_fall_once(self):
        import importlib

        import numpy as np

        solar, case = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️"), CASES["sunPath"]
        hours = np.linspace(6.0, 18.0, 241)
        for name, noon in (("S", case["southNoonWM2"]), ("Horiz", case["roofNoonWM2"])):
            curve = np.array([solar._facade_irradiance(name, h) for h in hours])
            self.assertAlmostEqual(hours[int(np.argmax(curve))], 12.0, places=6)
            self.assertAlmostEqual(float(curve.max()), noon, delta=case["toleranceWM2"])
            self.assertTrue(np.all(np.diff(curve[:121]) >= -1e-9) and np.all(np.diff(curve[120:]) <= 1e-9), name)
        self.assertAlmostEqual(float(np.degrees(solar._sun_angles(12.0)[0])), case["noonElevationDeg"], places=6)

    def test_window_rays_stay_inside_the_opening_through_the_wall(self):
        import importlib

        solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️")
        built = solar.summer_room()
        room, aim, wall = built["room"], built["direction"], built["window"]["wall"]
        low, high = solar.lit_band(room["win_lo"], room["win_hi"], wall, aim)
        self.assertLess(low, high)
        self.assertLess(high, room["win_hi"])
        self.assertAlmostEqual(low + wall * aim[1] / aim[0], room["win_lo"] + CASES["summerRoom"]["rayMarginM"], places=6)


if __name__ == "__main__":
    unittest.main()
