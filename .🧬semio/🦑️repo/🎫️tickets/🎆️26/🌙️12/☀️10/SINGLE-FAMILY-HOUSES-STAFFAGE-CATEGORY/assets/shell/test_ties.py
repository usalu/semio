"""🧪️ Checks of the slab ties against hand-worked cases: `python3 test_ties.py`."""
import math
import unittest

import ties


def core(ring, holes=()):
    return {"id": "core", "bone": "house", "material": "eps", "role": "body", "tone": 0.97, "kind": "extrude", "plane": "zx", "profile": [[z, x] for x, z in ring], "holes": [[[z, x] for x, z in h] for h in holes], "from": 3.0, "to": 3.25}


class Ties(unittest.TestCase):
    """🪜️ Girders in a floor of 8 x 5 m."""

    ring = [(0, 0), (8, 0), (8, 5), (0, 5)]

    def test_girders_fill_a_rectangle(self):
        runs = ties.runs(core(self.ring), "z", 0.4, 0.014, None, None, [])
        self.assertEqual(len(runs), 19)
        self.assertTrue(all(abs(r.end - r.start - (5 - 2 * ties.EDGE)) < 1e-9 for r in runs))

    def test_a_girder_lies_in_the_section(self):
        runs = ties.runs(core(self.ring), "z", 0.4, 0.014, None, None, [-3.15])
        self.assertTrue(any(abs(r.station + 3.15) < 1e-9 for r in runs))

    def test_an_opening_cuts_the_girders(self):
        runs = ties.runs(core(self.ring, [[(3, 1), (5, 1), (5, 2), (3, 2)]]), "z", 0.4, 0.014, None, None, [])
        cut = [r for r in runs if -5 < r.station < -3]
        self.assertGreater(len(cut), 6)
        self.assertEqual(len(cut), 2 * len({round(r.station, 6) for r in cut}))
        self.assertFalse([r for r in cut if r.start < 1.99 and r.end > 1.01])

    def test_a_turned_slab_keeps_its_girders_inside(self):
        a = math.radians(30)
        turned = [(x * math.cos(a) - z * math.sin(a), x * math.sin(a) + z * math.cos(a)) for x, z in self.ring]
        runs = ties.runs(core(turned), math.degrees(math.atan2(math.cos(a), -math.sin(a))), 0.4, 0.014, None, None, [])
        self.assertEqual(len(runs), 19)

    def test_equal_neighbours_become_one_repeated_solid(self):
        solids = ties.solids("core", core(self.ring), ties.runs(core(self.ring), "z", 0.4, 0.014, None, None, []), 0.014)
        self.assertEqual(len(solids), 1)
        self.assertEqual(solids[0]["repeat"]["count"], 19)

    def test_a_section_across_shows_each_girder_once(self):
        runs = ties.runs(core(self.ring), "z", 0.4, 0.014, None, None, [])
        cuts = ties.cuts(core(self.ring), runs, 0.014, "z", 2.5)
        self.assertEqual(len(cuts), 19)
        self.assertTrue(all(3.0 - 1e-9 <= v <= 3.25 + 1e-9 for ring in cuts for _, v in ring))

    def test_a_section_along_shows_one_zigzag(self):
        runs = ties.runs(core(self.ring), "z", 0.4, 0.014, None, None, [-3.15])
        cuts = ties.cuts(core(self.ring), runs, 0.014, "x", 3.15)
        self.assertEqual(len(cuts), 1)
        self.assertGreater(len(cuts[0]), 40)

    def test_girders_stand_only_on_what_lies_below(self):
        below = core([(0, 0), (8, 0), (8, 3), (0, 1)])
        runs = ties.runs(core(self.ring), "z", 0.4, 0.014, None, None, [], below)
        self.assertEqual(len(runs), 19)
        self.assertTrue(all(ties.EDGE - 1e-9 <= r.start and r.end <= 1 + 0.25 * -r.station for r in runs))

    def test_girders_run_through_a_second_layer(self):
        upper, lower = core(self.ring), {**core(self.ring), "id": "lower", "from": 2.8, "to": 3.0}
        house = "corner-football-house"
        fields, ties.FIELDS[house] = ties.FIELDS[house], [ties.Field("core", "z", under="lower")]
        try:
            document = {"asset": {"rig": {"bones": [{"id": "house", "parent": None, "x": 0, "y": 0}]}, "materials": [], "volumes": {"50": {"body": [upper, lower]}}, "representations": {"50": {"drawings": []}}}}
            solid = ties.set_ties(document, house)["asset"]["volumes"]["50"]["body"][-1]
        finally:
            ties.FIELDS[house] = fields
        self.assertAlmostEqual(min(v for _, v in solid["profile"]), 2.8)
        self.assertAlmostEqual(max(v for _, v in solid["profile"]), 3.25)


if __name__ == "__main__":
    unittest.main()
