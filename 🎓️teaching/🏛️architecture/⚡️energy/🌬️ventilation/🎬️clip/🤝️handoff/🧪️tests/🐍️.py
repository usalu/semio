"""🧪 Every value shown under the ridge of the summary house keeps clear of roof, furniture and air path while it counts, holds and flies to its card."""

import importlib
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SCRATCH = tempfile.TemporaryDirectory()
os.environ["SEMIO_TEACHING_OUTPUT_ROOT"] = SCRATCH.name
os.environ["SEMIO_TEACHING_LANGUAGE"] = "de"
os.environ.setdefault("SEMIO_TEACHING_PROFILE", "preview")
HANDOFF = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🌬️ventilation.🎬️clip.🤝️handoff.🐍️")


def box(mobject):
    return np.array([mobject.get_left()[0], mobject.get_bottom()[1], mobject.get_right()[0], mobject.get_top()[1]])


def visible(mobject):
    return any(max(m.get_fill_opacity(), m.get_stroke_opacity() if m.get_stroke_width() else 0.0) > 0.02 for m in mobject.family_members_with_points())


def box_distance(a, b):
    return float(np.hypot(max(b[0] - a[2], a[0] - b[2], 0.0), max(b[1] - a[3], a[1] - b[3], 0.0)))


def roof_distance(area, start, end):
    """📐 Shortest distance from the four corners of ``area`` to the roof line through ``start`` and ``end``; negative above it."""
    along = (end - start) / np.linalg.norm(end - start)
    down = np.array([along[1], -along[0]]) * np.sign(along[0])
    return min(float(down @ (np.array(corner) - start)) for corner in ((area[0], area[1]), (area[0], area[3]), (area[2], area[1]), (area[2], area[3])))


def played(case):
    """🎞️ Play the authored scene up to the last clause with such a value, without drawing, and return the house with each visible box of the values set under its ridge."""
    from manim import Wait, tempconfig
    from manim.renderer.cairo_renderer import CairoRenderer
    from manim.utils.exceptions import EndSceneEarlyException

    parts, values, frames = {}, [], []
    originals = {name: getattr(HANDOFF, name) for name in ("house_section", "furnish_house", "_airing", "math_label", "math_readout", "hold_for")}

    def keep(name):
        def build(*args, **kwargs):
            parts[name] = originals[name](*args, **kwargs)
            return parts[name]
        return build

    def value(name):
        def build(source, at, *args, **kwargs):
            made = originals[name](source, at, *args, **kwargs)
            house = parts.get("house_section")
            if house and np.isclose(at[0], house["roof_peak"][0]) and house["level_1"].get_top()[1] < at[1] < house["roof_peak"][1]:
                values.append((source() if callable(source) else source, source, made))
            return made
        return build

    def hold(scene, narration, key, **kwargs):
        originals["hold_for"](scene, narration, key, **kwargs)
        if key == case["until"]:
            raise EndSceneEarlyException()

    def record(renderer, scene, *args, **kwargs):
        shown = {id(m) for top in scene.mobjects for m in top.get_family()}
        frames.extend((source() if callable(source) else source, box(m)) for _, source, m in values if id(m) in shown and visible(m))

    patches = {**{n: keep(n) for n in ("house_section", "furnish_house", "_airing")}, **{n: value(n) for n in ("math_label", "math_readout")},
               "hold_for": hold, "_streams": lambda streams, rt, **kwargs: Wait(rt)}
    with tempconfig({"dry_run": True, "frame_rate": case["framesPerSecond"], "pixel_width": 64, "pixel_height": 36, "progress_bar": "none", "verbosity": "ERROR", "disable_caching": True}), \
            mock.patch.multiple(HANDOFF, **patches), mock.patch.object(CairoRenderer, "update_frame", record):
        getattr(HANDOFF, case["scene"])().render()
    return parts, frames


class ReadingsInTheHouse(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.case = CASES["readingsInTheHouse"]
        cls.parts, cls.frames = played(cls.case)
        house = cls.parts["house_section"]
        cls.peak = house["roof_peak"][:2]
        lower = float(house["roof"].family_members_with_points()[0].get_vertices()[:, 1].min())
        cls.drop = np.array([0.0, float(house["eave_left"][1]) - lower])
        cls.eaves = [house["eave_left"][:2], house["eave_right"][:2]]
        cls.inside = [(source, area) for source, area in cls.frames if area[1] < cls.peak[1]]
        cls.flying = [(source, area) for source, area in cls.frames if area[1] >= cls.peak[1]]

    def test_every_value_was_measured(self):
        self.assertLessEqual(set(self.case["shown"]), {source for source, _ in self.inside})
        self.assertEqual(len({source for source, _ in self.flying}), self.case["flights"])

    def test_values_keep_clear_of_both_roof_slopes(self):
        low = {}
        for source, area in self.inside:
            gap = min(roof_distance(area, *((eave - self.drop, self.peak - self.drop) if eave[0] < self.peak[0] else (self.peak - self.drop, eave - self.drop))) for eave in self.eaves)
            low[source] = min(gap, low.get(source, gap))
        self.assertEqual({s: round(g, 3) for s, g in low.items() if g < self.case["clearance"]}, {})

    def test_values_keep_clear_of_what_stands_below(self):
        furniture = [box(m) for m in self.parts["furnish_house"]["group"].family_members_with_points()]
        air = [np.tile(p.point_from_proportion(t)[:2], 2) for p in self.parts["_airing"] for t in np.linspace(0.0, 1.0, 200)]
        floor = box(self.parts["house_section"]["level_1"])
        for source, area in {(s, tuple(a)) for s, a in self.inside}:
            with self.subTest(value=source):
                self.assertGreaterEqual(min(box_distance(area, other) for other in (floor, *furniture)), self.case["clearance"])
                self.assertGreaterEqual(min(box_distance(area, point) for point in air) - self.case["airRadius"], self.case["clearance"])

    def test_flight_to_the_card_stays_above_the_roof(self):
        self.assertGreaterEqual(min(area[1] for _, area in self.flying) - self.peak[1], self.case["clearance"])


if __name__ == "__main__":
    unittest.main()
