"""↔️ The balance chart slides as one picture: every bar stays on its month at every moment, also after single bars were highlighted."""

from __future__ import annotations

import importlib
import json
import os
import sys
import unittest
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "de")

from manim import Scene, VGroup, config

regulations = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.📊️demand.🎬️clip.⚖️regulations.🐍️")
CASE = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))


def centre(mob):
    """📐 Horizontal centre measured with numpy over the raw points."""
    points = np.vstack([m.points for m in mob.get_family() if len(m.points)])
    return float((points[:, 0].min() + points[:, 0].max()) / 2)


class SlideTogetherTest(unittest.TestCase):
    def setUp(self):
        config.dry_run = True
        self.scene = Scene()
        self.chart = regulations._chart(r"Q")
        self.bars = VGroup(*[regulations._cell(self.chart, i, 0, 0.0, 0.5, regulations.LOSS_BLUE) for i in range(12)])
        self.scene.add(self.chart["group"], self.chart["months"], self.bars)

    def offsets(self):
        return np.array([centre(bar) - centre(letter) for bar, letter in zip(self.bars, self.chart["months"])])

    def follow(self):
        before = self.offsets()
        np.testing.assert_allclose(before, 0.0, atol=0.06)
        animations = [builder.build() for builder in regulations._slide(self.scene, self.chart, [self.chart["group"], self.chart["months"], self.bars], CASE["dx"])]
        self.assertEqual(len(animations), 3)
        for animation in animations:
            animation._setup_scene(self.scene)
            animation.begin()
        for alpha in CASE["alphas"]:
            with self.subTest(alpha=alpha):
                for animation in animations:
                    animation.interpolate(alpha)
                np.testing.assert_allclose(self.offsets(), before, atol=CASE["tolerance"])

    def test_every_bar_stays_on_its_month_while_the_chart_slides(self):
        self.follow()

    def test_highlighted_bars_do_not_run_ahead_of_the_chart(self):
        self.scene.remove(*[self.bars[i] for i in CASE["highlighted"]])
        self.scene.add(*[self.bars[i] for i in CASE["highlighted"]])
        self.assertNotIn(self.bars, self.scene.mobjects)
        self.follow()


if __name__ == "__main__":
    unittest.main()
