"""💬 German prose reaches the voice with units, ranges and signs in words; unknown signs fail loudly."""

import importlib
import json
import sys
import unittest
from pathlib import Path

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
PROSE = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.💬️prose.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))


class ProseTest(unittest.TestCase):
    def test_quantities_and_signs_become_words(self):
        for case in CASES["spoken"]:
            with self.subTest(text=case["text"]):
                self.assertEqual(PROSE.pronounce(case["text"]), case["de"])

    def test_spoken_text_is_stable(self):
        for case in CASES["spoken"]:
            with self.subTest(text=case["de"]):
                self.assertEqual(PROSE.pronounce(case["de"]), case["de"])

    def test_unknown_signs_fail(self):
        for text in CASES["failures"]:
            with self.subTest(text=text), self.assertRaises(PROSE.SpeechError):
                PROSE.pronounce(text)


if __name__ == "__main__":
    unittest.main()
