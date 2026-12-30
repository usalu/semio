"""🧪️ Tests of the measuring of finished pipes."""
import math
import unittest

import pipes

ASSET = {"rig": {"bones": [{"id": "house", "parent": None, "x": 0, "y": 0, "angleDeg": 0}]}, "volumes": {"50": {"body": []}}}


def pipe(points, radius=0.05):
    return {"id": "pipe", "bone": "house", "material": "steel", "kind": "loft", "sections": [{"at": list(p), "rx": radius, "ry": radius} for p in points]}


def plate(x, y):
    return {"id": f"plate-{x}", "bone": "house", "material": "steel", "kind": "box", "size": [0.2, 0.02, 0.2], "transform": {"translation": [x, y, 0]}}


def hoop(r=0.5):
    turn = [math.pi * n / 24 for n in range(13)]
    return [(0, 0, 0), *((r - r * math.cos(t), 1 + r * math.sin(t), 0) for t in turn), *((2 + r * math.sin(t), 1 + r * math.cos(t), 0) for t in turn), (2 + r, 0, 0)]


def faults(line, *held):
    solid = pipe(line)
    return pipes.measure({**ASSET, "volumes": {"50": {"body": [solid, *held]}}}, "50", solid)


class Pipes(unittest.TestCase):
    def test_a_hoop_on_plates_is_clean(self):
        found = faults(hoop(), plate(0, -0.01), plate(2.5, -0.01))
        self.assertEqual((found["faults"], found["bends"]), ([], 2))

    def test_an_end_in_the_air_is_found(self):
        self.assertEqual(len(faults(hoop(), plate(0, -0.01))["faults"]), 1)

    def test_a_kink_is_found(self):
        self.assertTrue(any("kink" in f for f in faults([(0, 0, 0), (0, 1, 0), (1, 1.2, 0), (2, 1, 0)])["faults"]))

    def test_a_turned_bone_is_followed(self):
        lean = {**ASSET, "rig": {"bones": [{"id": "house", "parent": None, "x": 0, "y": 0, "angleDeg": 90}]}, "volumes": {"50": {"body": [{**plate(0, 0), "bone": "site"}]}}}
        lean["rig"]["bones"].append({"id": "site", "parent": None, "x": -2, "y": 0})
        self.assertAlmostEqual(pipes.gap((0, 2, 0), lean, "pipe", "house")[0], 0, 6)


if __name__ == "__main__":
    unittest.main()
