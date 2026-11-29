"""🪭 Lamellae of a blind cast come from the stroke shapes of its catalog asset, posed and mirrored like the drawn cast."""

import importlib
import json
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

S = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧍️staffage.🐍️")
V = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CASE = json.loads(Path(__file__).with_name("🔣️lamellae.json").read_text(encoding="utf-8"))


class StrokesTest(unittest.TestCase):
    def test_every_lamella_is_posed_about_its_rig_bone_and_mirrored(self):
        strokes = S.staffage_strokes(CASE["cast"], CASE["region"])
        self.assertEqual(len(strokes), CASE["count"])
        for name, expected in CASE["strokes"].items():
            with self.subTest(name=name):
                np.testing.assert_allclose(strokes[name], np.array(expected), atol=CASE["tolerance"])

    def test_the_mirror_of_the_cast_is_the_only_difference_to_its_plain_twin(self):
        entry = {**{key: value for key, value in CASE["unmirroredEntry"].items() if key != "slat-0"}}
        with mock.patch.object(S, "_entry", return_value=entry):
            strokes = S.staffage_strokes("plain-twin", CASE["region"])
        np.testing.assert_allclose(strokes["slat-0"], np.array(CASE["unmirroredEntry"]["slat-0"]), atol=CASE["tolerance"])

    def test_unknown_region_is_loud(self):
        with self.assertRaises(KeyError):
            S.staffage_strokes(CASE["cast"], CASE["unknownRegion"])

    def test_faces_of_strokes_are_the_flat_run_between_the_lips(self):
        strokes = S.staffage_strokes(CASE["cast"], CASE["region"])
        faces = V.lamella_faces(strokes)
        self.assertEqual(len(faces), CASE["count"])
        for name, expected in CASE["faces"].items():
            with self.subTest(name=name):
                index = int(name.rsplit("-", 1)[1])
                np.testing.assert_allclose(np.array(faces[index]), np.array(expected), atol=CASE["tolerance"])


if __name__ == "__main__":
    unittest.main()
