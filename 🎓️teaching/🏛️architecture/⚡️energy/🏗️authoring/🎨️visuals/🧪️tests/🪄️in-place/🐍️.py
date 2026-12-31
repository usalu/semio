"""🪄 A transition played ``in_place`` stands exactly on its source or its target at every moment and is invisible at the change."""

from __future__ import annotations

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from manim import AnimationGroup, Rectangle, ReplacementTransform, VGroup

visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CASE = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))


def frame(spec):
    """🔲 Independent axis-aligned box of a declared endpoint."""
    return Rectangle(width=spec["width"], height=spec["height"], stroke_width=3).move_to([*spec["center"], 0.0])


def corners(mob):
    """📐 Lower-left and upper-right corner measured with numpy over the raw points."""
    return np.concatenate([mob.points.min(axis=0)[:2], mob.points.max(axis=0)[:2]])


def expected(spec):
    (x, y), w, h = spec["center"], spec["width"] / 2, spec["height"] / 2
    return np.array([x - w, y - h, x + w, y + h])


class InPlaceTest(unittest.TestCase):
    def follow(self, animation, drawn):
        animation.begin()
        for case in CASE["cases"]:
            with self.subTest(alpha=case["alpha"]):
                animation.interpolate(case["alpha"])
                np.testing.assert_allclose(corners(drawn()), expected(CASE[case["at"]]), atol=CASE["tolerance"])
                self.assertAlmostEqual(float(drawn().get_stroke_opacity()), case["level"], places=3)

    def test_single_ring_never_stands_between_two_terms(self):
        ring = ReplacementTransform(frame(CASE["source"]), frame(CASE["target"]), run_time=CASE["runTime"])
        self.follow(visuals.in_place(ring), lambda: ring.mobject)

    def test_every_member_of_a_group_changes_in_place(self):
        ring = ReplacementTransform(frame(CASE["source"]), frame(CASE["target"]), run_time=CASE["runTime"])
        self.follow(visuals.in_place(AnimationGroup(ring, run_time=CASE["runTime"])), lambda: ring.mobject)

    def test_target_mobject_keeps_its_own_opacity(self):
        target = VGroup(frame(CASE["target"]))
        ring = visuals.in_place(ReplacementTransform(VGroup(frame(CASE["source"])), target, run_time=CASE["runTime"]))
        ring.begin()
        for alpha in (0.6, 0.9, 1.0):
            ring.interpolate(alpha)
        self.assertEqual(float(target[0].get_stroke_opacity()), 1.0)


if __name__ == "__main__":
    unittest.main()
