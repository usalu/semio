"""🧪️ Checks of the skin stability: hand-worked cases, and the closed forms against numerical buckling with SciPy where it is installed (`.venv/bin/python3 test_stability.py`)."""
import math
import unittest

import stability

try:
    import numpy
    import scipy.linalg
except ImportError:
    numpy = None


class Stability(unittest.TestCase):
    """🥪️ Two thin skins held apart by EPS and ties."""

    def test_pins_stiffen_the_core(self):
        self.assertAlmostEqual(stability.pin_shear() / 1e6, 9.79, 2)

    def test_eps_alone_is_not_enough_and_pins_are(self):
        worst = max(stability.CASES, key=lambda c: stability.support(c)[0])
        load = stability.support(worst)[0]
        self.assertLess(stability.column(stability.HEIGHT, stability.EPS_G) / load, 1)
        self.assertGreater(stability.column(stability.HEIGHT, stability.EPS_G + stability.pin_shear()) / load, stability.SAFE)

    def test_every_house_holds(self):
        for case in stability.CASES:
            with self.subTest(case=case.id):
                self.assertEqual(stability.faults(case), [])

    def test_cracked_chord_balances_its_moment(self):
        x, stress = stability.chord_stress(6.488e6, 3.7, 8, 20)
        self.assertAlmostEqual(stress * x / 2 * 4 * 0.06 * (3.7 - 0.3 - x / 3) / 6.488e6, 1, 6)

    def test_girder_carries_the_shear(self):
        spacing, diameter = stability.girder(46e3, 0.41)
        self.assertLessEqual(stability.girder_force(46e3, 0.41, spacing), stability.girder_limit(diameter, 0.41))

    def test_lattice_stays_between_the_skins(self):
        band = stability.lattice(0, 7, 6.26, 6.61, 0.018)
        self.assertAlmostEqual(min(v for _, v in band), 6.26)
        self.assertAlmostEqual(max(v for _, v in band), 6.61)
        (u0, v0), (u1, v1) = band[0], band[1]
        (w0, z0) = band[-1]
        self.assertAlmostEqual((z0 - v0) * abs(u1 - u0) / math.dist((u0, v0), (u1, v1)), 0.018, 2)

    @unittest.skipIf(numpy is None, "SciPy is not installed")
    def test_column_against_finite_elements(self):
        n, h, shear = 80, stability.HEIGHT, (stability.EPS_G + stability.pin_shear()) * stability.LEVER ** 2 / stability.CORE
        bending, l = stability.bending(), h / n
        k, g = numpy.zeros((2 * n + 2, 2 * n + 2)), numpy.zeros((2 * n + 2, 2 * n + 2))
        for e in range(n):
            at = numpy.ix_([2 * e, 2 * e + 1, 2 * e + 2, 2 * e + 3], [2 * e, 2 * e + 1, 2 * e + 2, 2 * e + 3])
            slope = numpy.array([-1 / l, -0.5, 1 / l, -0.5])
            turn = numpy.array([0, -1 / l, 0, 1 / l])
            rise = numpy.array([-1 / l, 0, 1 / l, 0])
            k[at] += l * (shear * numpy.outer(slope, slope) + bending * numpy.outer(turn, turn))
            g[at] += l * numpy.outer(rise, rise)
        free = [i for i in range(2 * n + 2) if i not in (0, 2 * n)]
        k, g = k[numpy.ix_(free, free)], g[numpy.ix_(free, free)]
        largest = scipy.linalg.eigh(g, k, eigvals_only=True)[-1]
        self.assertAlmostEqual(1 / largest / stability.column(h, stability.EPS_G + stability.pin_shear()), 1, 2)

    @unittest.skipIf(numpy is None, "SciPy is not installed")
    def test_wrinkling_against_its_waves(self):
        lengths = numpy.linspace(0.05, 3, 20000)
        k = math.pi / lengths
        waves = stability.skin_bending() * k ** 2 + stability.pin_bed() / k ** 2
        self.assertAlmostEqual(float(waves.min()) / stability.SKIN / stability.wrinkling(), 1, 3)


if __name__ == "__main__":
    unittest.main()
