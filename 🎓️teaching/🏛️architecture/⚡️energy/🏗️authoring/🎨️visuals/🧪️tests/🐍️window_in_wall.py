"""🧪 Every window of the shared section builders sits completely in its wall: the sash spans the full wall thickness and wall blocks of that thickness close the opening above and below."""

from __future__ import annotations

import importlib
import json
import unittest
from pathlib import Path

VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️window_in_wall.json").read_text(encoding="utf-8"))
TOL = CASES["tolerance"]


def x_span(mobject):
    xs = [v[0] for v in mobject.get_vertices()] if hasattr(mobject, "get_vertices") else [mobject.get_left()[0], mobject.get_right()[0]]
    return min(xs), max(xs)


def bounds(piece):
    return piece.get_left()[0], piece.get_right()[0], piece.get_bottom()[1], piece.get_top()[1]


def assert_window_in_wall(test, window, wall, below, above):
    left, right = x_span(window["sash"][0])
    test.assertAlmostEqual(right - left, wall, delta=TOL)
    test.assertAlmostEqual((left + right) / 2, window["x"], delta=TOL)
    for piece in (below, above):
        p_left, p_right, _, _ = bounds(piece)
        test.assertAlmostEqual(p_left, window["x"] - wall / 2, delta=TOL)
        test.assertAlmostEqual(p_right, window["x"] + wall / 2, delta=TOL)
    test.assertAlmostEqual(bounds(below)[3], window["sill"], delta=TOL)
    test.assertAlmostEqual(bounds(above)[2], window["lintel"], delta=TOL)


class HouseSectionWindowTest(unittest.TestCase):
    def test_house_windows_span_the_wall_between_wall_blocks(self):
        for scale in CASES["houseScales"]:
            with self.subTest(scale=scale):
                house = VISUALS.house_section(scale=scale)
                blocks = list(house["walls"][0])
                for index, window in enumerate(house["windows"]):
                    self.assertAlmostEqual(window["wall"], house["wall"], delta=TOL)
                    assert_window_in_wall(self, window, house["wall"], blocks[index], blocks[index + 1])


class RoomSectionWindowTest(unittest.TestCase):
    def test_room_windows_span_the_wall_between_wall_blocks(self):
        for case in CASES["rooms"]:
            with self.subTest(**case):
                build = VISUALS.real_room_section if case["real"] else VISUALS.room_section
                room = build([0.0, 0.0, 0.0], w=case["w"], h=case["h"], window_side=case["side"])
                self.assertEqual(len(room["windows"]), 2 if case["side"] == "both" else 1)
                for window in room["windows"]:
                    left_side = window["inward"] > 0
                    wall_pieces = room["wall_l"] if left_side else room["wall_r"]
                    self.assertAlmostEqual(window["wall"], room["wall"], delta=TOL)
                    below, above = list(wall_pieces)
                    assert_window_in_wall(self, window, room["wall"], below, above)


if __name__ == "__main__":
    unittest.main()
