"""🧪 Synthetic morph benchmark scene on the declarative stage: the same content as `fixture_synthetic.py` (four multi-part drawings to cell tokens, a 24-part scatter, a 24-to-1 gather, a retext), one transition document next to this file. Plain Manim shapes and the public facade only."""
import importlib
import os
from pathlib import Path

import numpy as np
from manim import DOWN, Line, RoundedRectangle, Scene, Square, Text, VGroup

_morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
ITEMS = int(os.environ.get("SYN_ITEMS", "24"))
DOCUMENT = Path(__file__).with_name("🔀️transitions") / "🔣️.json"


def _drawing(centre, colour):
    body = RoundedRectangle(width=1.6, height=0.7, corner_radius=0.12, stroke_color=colour, fill_color=colour, fill_opacity=0.35).move_to(centre)
    windows = [Square(0.18, stroke_color=colour, fill_color="#ffffff", fill_opacity=0.5).move_to(centre + np.array([dx, 0.05, 0])) for dx in (-0.5, 0.0, 0.5)]
    door = Line(centre + np.array([-0.7, -0.35, 0]), centre + np.array([0.7, -0.35, 0]), stroke_color=colour)
    return VGroup(body, *windows, door)


def _small(centre, colour):
    return VGroup(Square(0.22, stroke_color=colour, fill_color=colour, fill_opacity=0.5), Square(0.08, stroke_color="#ffffff", fill_color="#ffffff", fill_opacity=0.8)).move_to(centre)


class MorphBench(Scene):
    def construct(self):
        stage = _morph.stage(self, str(DOCUMENT))
        colours = ["#4C9AFF", "#36B37E", "#FFAB00", "#FF5630"]
        for i, colour in enumerate(colours):
            centre = np.array([-4.5 + 3.0 * i, 2.4, 0.0])
            stage.bind(f"cap{i}.drawing", _drawing(centre, colour))
            stage.bind(f"cap{i}.cell", _morph.token("ABCD"[i], kind="cell", color=colour).move_to(centre + DOWN * 0.0))
            self.add(stage.mobject(f"cap{i}.drawing"))
            self.play(stage.transition(f"cap{i}.to-cell"))
            self.wait(0.3)
        stage.bind("items.small", [_small(np.array([-4.2 + 0.8 * (i % 12), 0.6 - 0.8 * (i // 12), 0.0]), colours[i % 4]) for i in range(ITEMS)])
        stage.bind("items.tokens", [_morph.token(str(i), kind="item", color=colours[i % 4]).move_to(np.array([-4.2 + 0.8 * (i % 12), -1.4 - 0.8 * (i // 12), 0.0])) for i in range(ITEMS)])
        stage.bind("items.total", _morph.token(str(ITEMS), kind="number", color="#4C9AFF").move_to(np.array([0.0, -3.0, 0.0])))
        self.add(stage.mobject("items.small"))
        self.wait(0.3)
        self.play(stage.transition("items.scatter"))
        self.wait(0.3)
        self.play(stage.transition("items.gather"))
        self.wait(0.3)
        stage.bind("text.a", Text("123", font_size=36).move_to(np.array([3.0, -3.0, 0.0])))
        stage.bind("text.b", Text("456", font_size=36).move_to(np.array([3.0, -3.0, 0.0])))
        self.add(stage.mobject("text.a"))
        self.play(stage.transition("text.retext"))
        self.wait(0.5)
