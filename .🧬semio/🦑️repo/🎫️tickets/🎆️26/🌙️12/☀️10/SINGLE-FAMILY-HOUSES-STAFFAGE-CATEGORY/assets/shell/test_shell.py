"""🧪️ Checks of the shell kit against hand-worked cases: `python3 test_shell.py`."""
import math
import unittest

import shell


class Shell(unittest.TestCase):
    """🥪️ Layers, relief, beam windows and pipe lines."""

    def test_layers_fill_the_wall(self):
        self.assertAlmostEqual(shell.OUTER + shell.CORE + shell.INNER, shell.WALL)
        parts = shell.slab(2.95, 3.35)
        self.assertEqual((parts[0][1], parts[-1][2]), (2.95, 3.35))
        self.assertTrue(all(abs(a[2] - b[1]) < 1e-9 for a, b in zip(parts, parts[1:])))

    def test_stiffness_of_four_skins(self):
        area, inertia = shell.stiffness(3.7)
        self.assertAlmostEqual(area, 0.888)
        self.assertAlmostEqual(inertia, 1.01306, 4)

    def test_ribs_respect_openings_and_edges(self):
        ring, hole = [(0, 0), (6, 0), (6, 3), (0, 3)], (2, 3, 1, 2)
        ribs = shell.ribs(ring, [hole], 7)
        self.assertEqual(ribs, shell.ribs(ring, [hole], 7))
        self.assertAlmostEqual(min(r[0] for r in ribs), 0)
        self.assertAlmostEqual(max(r[1] for r in ribs), 6)
        self.assertFalse([r for r in ribs if r[0] < 3.06 - 1e-9 and r[1] > 1.94 + 1e-9 and r[2] < 2.06 - 1e-9 and r[3] > 0.94 + 1e-9])

    def test_ornament_is_never_cut(self):
        for figure in shell.ornament([(0, 0), (5, 0), (5, 3), (0, 3)], [(2, 3, 1, 2)], (0.5, 0.5), (0.4, 0.4)):
            self.assertTrue(all(0 < u < 5 and 0 < v < 3 and not (2 < u < 3 and 1 < v < 2) for u, v in figure))

    def test_beam_windows(self):
        self.assertEqual(shell.beam_windows([1.5, 3.5], (0.6, 0.6), 1.0, 2.7), [])
        self.assertEqual(len(shell.beam_windows([1.5, 2.3], (0.6, 0.6), 0.2, 2.7)), 2)

    def test_pipe_is_one_smooth_line(self):
        line = shell.pipe_line([(0, 0, 0), (0, 3, 0), (4, 3, 0)], [1.0])
        self.assertEqual(shell.pipe_faults(line, 0.168), [])
        length = sum(math.dist(a, b) for a, b in zip(line, line[1:]))
        self.assertAlmostEqual(length, 2 + math.pi / 2 + 3, 2)
        self.assertTrue(shell.pipe_faults([(0, 0, 0), (0, 3, 0), (4, 3, 0)], 0.168))
        with self.assertRaises(ValueError):
            shell.pipe_line([(0, 0, 0), (0, 1, 0), (4, 1, 0)], [2.0])

    def test_chord_of_the_slope_house(self):
        self.assertEqual(shell.chord(3.65e6, 1.04e6, 3.7), (8, 20, 24.4))


if __name__ == "__main__":
    unittest.main()
