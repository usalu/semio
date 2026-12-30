"""🧪️ Tests of the search for open insulation."""
import unittest

import closed

ASSET = {"rig": {"bones": [{"id": "site", "parent": None, "x": 0, "y": 0}, {"id": "house", "parent": "site", "x": -10, "y": 0}]}}


def cut(id, material, x, y, w, h):
    return {"id": id, "bone": "house", "role": "body", "filled": True, "cut": True, "z": 1, "material": material, "kind": "rect", "x": x, "y": y, "w": w, "h": h}


def lengths(*shapes):
    return [f[0] for f in closed.open_edges(ASSET, {"viewpoint": "front", "geometry": list(shapes)})]


RING = [cut("under", "concrete", 0, 0, 1, 0.06), cut("over", "concrete", 0, 0.34, 1, 0.06), cut("start", "concrete", 0, 0.06, 0.06, 0.28)]
CORE = cut("core", "eps", 0.06, 0.06, 0.88, 0.28)


class Closed(unittest.TestCase):
    def test_a_core_within_concrete_is_closed(self):
        self.assertEqual(lengths(CORE, *RING, cut("end", "concrete", 0.94, 0.06, 0.06, 0.28)), [])

    def test_a_missing_edge_is_found(self):
        self.assertEqual(len(lengths(CORE, *RING)), 1)

    def test_soil_closes_nothing(self):
        self.assertEqual(len(lengths(CORE, *RING, cut("ground", "soil", 0.94, 0, 1, 0.4))), 1)

    def test_two_cores_close_each_other(self):
        self.assertEqual(lengths(CORE, *RING, cut("next", "eps", 0.94, 0.06, 0.5, 0.28), cut("low", "concrete", 0.94, 0, 0.5, 0.06), cut("high", "concrete", 0.94, 0.34, 0.5, 0.06), cut("end", "concrete", 1.44, 0, 0.06, 0.4)), [])


if __name__ == "__main__":
    unittest.main()
