"""📏 Verify that glyphs supplied by a fallback face stand on the baseline of the requested face, against FreeType outlines read through Pillow."""
from __future__ import annotations

import importlib
import json
import sys
import tempfile
import unittest
from functools import lru_cache
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
ORACLE_PX = 2000


@lru_cache(maxsize=None)
def ink(path, character: str) -> tuple[float, float]:
    """🖋️ Bottom and top of a glyph above its baseline in em, measured by FreeType.

    https://pillow.readthedocs.io/en/stable/reference/ImageFont.html
    """
    from PIL import Image, ImageDraw, ImageFont

    canvas = Image.new("L", (3 * ORACLE_PX, 3 * ORACLE_PX))
    ImageDraw.Draw(canvas).text((ORACLE_PX, 2 * ORACLE_PX), character, fill=255, font=ImageFont.truetype(str(path), ORACLE_PX), anchor="ls")
    _left, top, _right, bottom = canvas.getbbox()
    return 2 - bottom / ORACLE_PX, 2 - top / ORACLE_PX


class FallbackBaselineTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        from manim import tempconfig

        cls.fonts = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔤️fonts.🐍️")
        cls.theme = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️theme.🐍️")
        cls.directory = tempfile.TemporaryDirectory()
        cls.settings = tempconfig({"media_dir": cls.directory.name, "text_dir": str(Path(cls.directory.name) / "t")})
        cls.settings.__enter__()
        cls.fonts.body_text(CASES["warmup"], font_size=CASES["size"], color="#FFFFFF")

    @classmethod
    def tearDownClass(cls):
        cls.settings.__exit__(None, None, None)
        cls.directory.cleanup()

    def measured(self, text: str, size: float) -> list[tuple[float, float]]:
        glyphs = self.fonts.body_text(text, font_size=size, color="#FFFFFF")
        base = float(glyphs[0].get_bottom()[1])
        cap = float(glyphs[0].height)
        return [((float(g.get_bottom()[1]) - base) / cap, (float(g.get_top()[1]) - base) / cap) for g in glyphs]

    def expected(self, character: str, font: str) -> tuple[float, float]:
        sources = self.theme.font_sources()
        cap = ink(sources[CASES["requested"]][0], "H")[1]
        return tuple(value / cap for value in ink(sources[font][0], character))

    def test_fallback_glyphs_have_the_declared_outline_on_the_shared_baseline(self):
        for size in (CASES["size"], 22):
            for case in CASES["glyphs"]:
                with self.subTest(character=case["character"], size=size):
                    actual = self.measured("H" + case["character"], size)[1]
                    for value, wanted in zip(actual, self.expected(case["character"], case["font"])):
                        self.assertAlmostEqual(value, wanted, delta=CASES["tolerance"])

    def test_every_glyph_of_a_mixed_word_keeps_its_own_height(self):
        fonts = {case["character"]: case["font"] for case in CASES["glyphs"]}
        for word in CASES["words"]:
            for character, actual in zip(word, self.measured(word, CASES["size"]), strict=True):
                if character in fonts:
                    with self.subTest(word=word, character=character):
                        self.assertAlmostEqual(actual[0], self.expected(character, fonts[character])[0], delta=CASES["tolerance"])


if __name__ == "__main__":
    unittest.main()
