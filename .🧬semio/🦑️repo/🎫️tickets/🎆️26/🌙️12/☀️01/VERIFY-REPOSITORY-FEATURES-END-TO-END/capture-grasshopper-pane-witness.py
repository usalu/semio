"""🎥 Render the actual fixed label helpers with the production panes at preview resolution."""

import importlib
from pathlib import Path
import sys

from manim import Scene, tempconfig
import numpy as np


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
anatomy = importlib.import_module("🎓️teaching.🏛️architecture.🦗️grasshopper.🎬️clip.🦴️anatomy.🐍️")
language, destination = sys.argv[1:]
author = anatomy.Beat1_Anatomy.__new__(anatomy.Beat1_Anatomy)


class PaneWitness(Scene):
    """🎨 Render the English or German callout examples without regenerating the tower geometry."""

    def construct(self):
        language_label = {"en": "Perspective", "de": "Perspektive"}[language]
        rejected = {"en": "[1] exists in 24 branches · 24 capsules", "de": "[1] existiert in 24 Ästen · 24 Kapseln"}[language]
        zero = {"en": "ΔZ 0 → 0.0 m", "de": "ΔZ 0 → 0,0 m"}[language]
        eight = {"en": "ΔZ 8 → 22.4 m", "de": "ΔZ 8 → 22,4 m"}[language]
        canvas = author.gh_background(at=anatomy.SHEET, width=anatomy.SHEET_W, height=anatomy.SHEET_H)
        viewport = author.gh_viewport(at=anatomy.VIEW, width=anatomy.VIEW_W, height=anatomy.VIEW_H, label=language_label)
        chip = author._tag(rejected, anatomy._at(2.3, -1.4), color=anatomy.RED)
        self.add(canvas, viewport, chip)
        self.add(*author._tower_mark(zero, np.array([3.4, -1.7, 0.0]), -0.6, 0))
        self.add(*author._tower_mark(eight, np.array([6.25, 0.1, 0.0]), 0.6, 0))


with tempconfig({"media_dir": destination, "images_dir": destination, "output_file": f"pane-{language}", "write_to_movie": False,
                 "save_last_frame": True, "pixel_width": 854, "pixel_height": 480, "frame_rate": 15}):
    PaneWitness().render()
