"""🧪️ Tests of what a drawing keeps."""
import copy
import unittest

import visible

RIG = {"bones": [{"id": "site", "parent": None, "x": 0, "y": 0}, {"id": "house", "parent": "site", "x": -10, "y": 0}]}


def rect(id, z, x, y, w, h, **more):
    return {"id": id, "bone": "house", "role": "body", "filled": True, "z": z, "kind": "rect", "x": x, "y": y, "w": w, "h": h, **more}


def hidden(*shapes, viewpoint="front", denominator=50):
    return visible.covered({"rig": RIG}, {"viewpoint": viewpoint, "geometry": list(shapes)}, denominator)


class Visible(unittest.TestCase):
    def test_a_wall_behind_a_gate_leaves(self):
        self.assertEqual(hidden(rect("wall", 1, 0.2, 0, 2, 2), rect("gate", 2, 0, 0, 3, 2)), {"wall"})

    def test_several_surfaces_cover_together(self):
        self.assertEqual(hidden(rect("wall", 1, 0, 0, 2, 2), rect("a", 2, 0, 0, 1, 2), rect("b", 3, 1, 0, 1, 2)), {"wall"})

    def test_glass_covers_nothing(self):
        self.assertEqual(hidden(rect("wall", 1, 0, 0, 2, 2), rect("glass", 2, 0, 0, 2, 2, role="glazing")), set())

    def test_the_cut_and_the_open_stay(self):
        line = {"id": "line", "bone": "house", "role": "detail", "filled": False, "z": 1, "kind": "poly", "closed": False, "points": [[0, 0], [1, 1]]}
        self.assertEqual(hidden(line, rect("cut", 1, 0, 0, 1, 1, cut=True), rect("front", 2, 0, 0, 2, 2)), set())

    def test_a_hole_shows_what_is_behind(self):
        wall = {"id": "front", "bone": "house", "role": "body", "filled": True, "z": 2, "kind": "path", "d": "M 0 0 L 4 0 L 4 4 L 0 4 Z M 1 1 L 2 1 L 2 2 L 1 2 Z"}
        self.assertEqual(hidden(rect("seen", 1, 1, 1, 1, 1), rect("unseen", 1, 2.5, 1, 1, 1), wall), {"unseen"})

    def test_a_sill_that_peeps_out_by_a_line_leaves_and_a_board_stays(self):
        coping = rect("coping", 9, -1, 0, 5, 1)
        self.assertEqual(hidden(rect("sill", 1, 0, 0.82, 2.4, 0.19), coping), {"sill"})
        self.assertEqual(hidden(rect("board", 1, 0, 0.82, 2.4, 0.3), coping), set())

    def test_a_side_view_places_shapes_by_their_bones(self):
        wall, gate = rect("wall", 1, 10, 0, 1, 1), rect("gate", 2, 0, 0, 1, 1, bone="site")
        self.assertEqual(hidden(wall, gate, viewpoint="elevation"), {"wall"})
        self.assertEqual(hidden(wall, gate, viewpoint="front"), set())

    def test_every_drawing_keeps_its_texts(self):
        text = {"id": "wall", "kind": "text", "x": 0, "y": 0}
        document = {"asset": {"rig": RIG, "representations": {"50": {"drawings": [{"viewpoint": "front", "geometry": [text, rect("wall", 1, 0, 0, 1, 1), rect("gate", 2, 0, 0, 1, 1)]}]}, "100": {}}}}
        self.assertEqual(visible.keep_visible(document), 1)
        self.assertEqual([s["id"] for s in document["asset"]["representations"]["50"]["drawings"][0]["geometry"]], ["wall", "gate"])
        self.assertEqual(visible.keep_visible(copy.deepcopy(document)), 0)


if __name__ == "__main__":
    unittest.main()
