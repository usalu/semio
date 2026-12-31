import importlib, sys
from pathlib import Path
import numpy as np
from manim import *
root = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
V = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")

class Casts(Scene):
    def construct(self):
        m = 3.0
        g = V.staffage_motion("ventilation-need-worker-typing", unit=m, anchor=np.array([-3.0, -2.0, 0.0]), rate=0.0)
        print("worker", round(g.get_left()[0]+3,2), round(g.get_right()[0]+3,2), round(g.get_top()[1]+2,2))
        h = V.staffage_motion("shared-person-neutral", unit=m, anchor=np.array([2.0, -2.0, 0.0]), rate=0.0)
        print("neutral", round(h.get_left()[0]-2,2), round(h.get_right()[0]-2,2), round(h.get_top()[1]+2,2))
        gs = [g, h, Line([-7, -2, 0], [7, -2, 0], color=GREY)]
        self.add(*gs)
