"""🧪️ Tests of the shear in the bridge walls, their windows and the stiffness of the decks."""
import math
import unittest

import deck
import shear

CASE = shear.CASES["slope"]
WINDOW = shear.Window(4.0, 4.6, 1.2, 1.9, 0.6)


class Walls(unittest.TestCase):
    def test_the_line_load_gives_back_the_moment(self):
        self.assertAlmostEqual(2 * shear.forces(CASE) * CASE.reach ** 2 / 2, shear.stability.moment(CASE), 3)

    def test_struts_by_hand(self):
        self.assertAlmostEqual(shear.strut(3.0) / 1e6, 0.12 * 3.0 * 0.528 * 17 / 2, 6)

    def test_a_light_web_is_led_by_its_steel(self):
        self.assertAlmostEqual(shear.web(1e-4, 3.0), 1e-4 * 435e6 * 3.0 * 2.5, 3)

    def test_wider_windows_cost_more(self):
        wide = WINDOW._replace(b=5.4, width=1.4)
        narrow, broad = (shear.check(CASE, [w], "Q188A")[1] for w in (WINDOW, wide))
        self.assertAlmostEqual(broad / narrow, 1.4 / 0.6, 6)

    def test_close_windows_load_their_post(self):
        near, far = ([WINDOW, WINDOW._replace(a=4.6 + gap, b=5.2 + gap)] for gap in (0.3, 1.2))
        self.assertGreater(shear.check(CASE, near, "Q188A")[0]["posts"], shear.check(CASE, far, "Q188A")[0]["posts"])

    def test_the_corner_house_needs_its_heavier_mesh(self):
        corner, window = shear.CASES["corner"], [shear.Window(2.65, 3.25, 1.59, 2.91, 0.6)]
        self.assertGreater(max(shear.check(corner, window, "Q188A")[0].values()), 1)
        self.assertLess(max(shear.check(corner, window, "Q335A")[0].values()), 1)

    def test_a_hole_is_read_from_the_support(self):
        solid = {"id": "west-wall-inner-skin", "plane": "xy", "profile": [[-8, -3], [10, 6.65]], "holes": [[[6.3, 4.15], [6.9, 4.15], [6.9, 4.75], [6.3, 4.75]]]}
        found = shear.windows({"volumes": {"50": {"body": [solid]}}}, shear.WALLS[0])
        self.assertEqual([tuple(round(v, 2) for v in w) for w in found], [(6.3, 6.9, 1.2, 1.9, 0.6)])


class Decks(unittest.TestCase):
    def test_every_deck_holds(self):
        for d in deck.DECKS:
            with self.subTest(deck=d.id):
                self.assertEqual(deck.faults(d), [])

    def test_the_thin_court_roof_failed(self):
        thin = next(d for d in deck.DECKS if d.id.startswith("street, basket"))._replace(arm=0.31)
        self.assertEqual(deck.faults(thin), ["cracks", "frequency"])

    def test_frequency_of_a_beam_without_shear_give(self):
        d = deck.DECKS[0]
        beam = math.pi / 2 * math.sqrt(deck.bending(d) * 9.81 / d.permanent / d.span ** 4)
        self.assertLess(deck.frequency(d), beam)


if __name__ == "__main__":
    unittest.main()
