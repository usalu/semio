"""⏱️ A render profile never changes the duration of a transition: the preview swap and the full morph of the same document span exactly the same time, for every recipe, relation and correspondence, with and without stagger (`lag`).

The cases are language-agnostic (`🔣️.cases.json`). The independent oracle is the same equation Manim's `LaggedStart` implements (also used by the timeline tests): a group of N elements staggered by `lag` (capped by `limit`) spans `duration + (N - 1) * lag`; the case list names N where it is derivable, every other case only asserts that both profiles agree.
"""

from __future__ import annotations

import importlib
import json
import os
import tempfile
import unittest
from pathlib import Path

manim = importlib.import_module("manim")
stage_module = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🎭️stage.🐍️")
spec = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.📋️spec.🐍️")
profile_module = importlib.import_module(stage_module.PROFILE_MODULE)
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
CONFIG = {"write_to_movie": False, "disable_caching": True, "verbosity": "ERROR", "progress_bar": "none", "save_last_frame": False, "pixel_width": 32, "pixel_height": 18, "frame_rate": CASES["fps"]}
DURATION = 1.4


def part(x, y):
    """▭ One small square part."""
    return manim.Square(0.4, fill_color=manim.RED, fill_opacity=0.9, stroke_color=manim.RED).move_to([x, y, 0])


def parts(count, x0, y0):
    """🧩 `count` keyed parts in a row, or one plain mobject for a single part."""
    return part(x0, y0) if count == 1 else {str(i): part(x0 + 0.6 * i, y0) for i in range(count)}


def document(case):
    """📄 A one-transition document of a case."""
    timing = {"duration": DURATION, "easing": "smooth", "lag": case["lag"], **({"limit": case["limit"]} if "limit" in case else {})}
    endpoint = lambda entity: {"entity": entity, "revision": 1, "sampling": "snapshot"}
    return {"version": 1, "transitions": [{"id": "t", "intent": "transformation", "source": endpoint("s"), "target": endpoint("d"), "relation": case["relation"], "correspondence": case["correspondence"], "recipe": case["recipe"], "timing": timing,
                                          "placement": {"space": "scene", "anchor": "center", "fit": "contain", "uniform": True}}]}


def span(case, profile, folder):
    """⏲ Seconds the transition of `case` plays under `profile`."""
    os.environ["SEMIO_TEACHING_PROFILE"] = profile
    profile_module.reset()
    path = Path(folder) / f"{case['name'].replace(' ', '-')}.json"
    path.write_text(json.dumps(document(case)), encoding="utf-8")
    with manim.tempconfig(CONFIG):
        scene = manim.Scene()
        stage = stage_module.stage(scene, path)
        stage.bind("s", parts(case["source"], -4, 0))
        stage.bind("d", parts(case["target"], 2, 2))
        scene.add(stage.mobject("s"))
        animation = stage.transition("t")
        return float(animation.run_time)


class ProfilesKeepTheSpan(unittest.TestCase):
    def setUp(self):
        self.saved = os.environ.get("SEMIO_TEACHING_PROFILE")
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.restore)

    def restore(self):
        self.folder.cleanup()
        if self.saved is None:
            os.environ.pop("SEMIO_TEACHING_PROFILE", None)
        else:
            os.environ["SEMIO_TEACHING_PROFILE"] = self.saved
        profile_module.reset()

    def test_preview_and_final_span_the_same_time(self):
        for case in CASES["cases"]:
            for lag in (0.0, case["lag"]):
                variant = {**case, "lag": lag}
                with self.subTest(case=case["name"], lag=lag):
                    self.assertAlmostEqual(span(variant, "preview", self.folder.name), span(variant, "final", self.folder.name), places=9)

    def test_a_stagger_never_shortens_the_declared_duration(self):
        for case in CASES["cases"]:
            with self.subTest(case=case["name"]):
                self.assertGreaterEqual(span(case, "preview", self.folder.name), DURATION - 1e-9)


if __name__ == "__main__":
    unittest.main()
