"""🧪 Terms, air flows and the plate exchanger agree with the decisions on content for 2027."""

import ast
import json
import math
import re
import unittest
from pathlib import Path

CHAPTERS = Path(__file__).resolve().parent.parent
CASES = json.loads(Path(__file__).with_name("🔣️.terms.json").read_text(encoding="utf-8"))


def narrations():
    """🗣️ Every spoken clause as (chapter, scene, key) with its English and German text."""
    found = {}
    for script in sorted(CHAPTERS.glob("*/🐍️.py")):
        for scene in ast.parse(script.read_text(encoding="utf-8")).body:
            for node in scene.body if isinstance(scene, ast.ClassDef) else ():
                if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") == "NARRATION":
                    found |= {(script.parent.name, scene.name, key): {"en": en, "de": de} for key, en, de in ast.literal_eval(node.value)}
    return found


class VentilationTerms(unittest.TestCase):
    """📖 One word, one symbol and one meaning per quantity."""

    def test_outdated_terms_are_gone(self):
        for source in CASES["sources"]:
            text = (CHAPTERS / source).read_text(encoding="utf-8")
            for reason, pattern in CASES["forbidden"].items():
                with self.subTest(source=source, reason=reason):
                    self.assertEqual(re.findall(pattern, text), [])

    def test_sensible_heat_is_introduced_once(self):
        case = CASES["introduction"]
        places = [key for key, text in narrations().items() if case["word"] in text["de"]]
        self.assertEqual(places, [(case["chapter"], case["scene"], case["clause"])])
        self.assertIn(case["text"], narrations()[places[0]]["de"])
        for source in CASES["sources"]:
            count = (CHAPTERS / source).read_text(encoding="utf-8").count(case["word"])
            self.assertEqual(count, 1 if source.startswith(case["chapter"]) else 0, source)

    def test_clauses_state_the_decided_content(self):
        spoken = narrations()
        for case in CASES["clauses"]:
            text = spoken[case["chapter"], case["scene"], case["clause"]]
            for language in ("de", "en"):
                with self.subTest(scene=case["scene"], language=language):
                    self.assertIn(case[language], text[language])

    def test_hygiene_demand_and_house_air_flow_are_two_quantities(self):
        case = CASES["airflow"]
        self.assertEqual(case["persons"] * case["perPersonM3H"], case["hygieneM3H"])
        self.assertEqual(case["volumeM3"] * case["minimumPerHour"], case["houseM3H"])
        self.assertLess(case["hygieneM3H"], case["houseM3H"])

    def test_extract_air_stays_above_the_dew_point_of_summer_air(self):
        case = CASES["dewPoint"]
        ratio = case["humidityGKg"] / 1000.0
        vapour = math.log(case["pressurePa"] * ratio / (0.622 + ratio) / 611.2)
        dew = 243.12 * vapour / (17.62 - vapour)
        self.assertAlmostEqual(dew, case["expectedC"], delta=case["toleranceK"])
        self.assertGreater(case["extractC"], dew)


if __name__ == "__main__":
    unittest.main()
