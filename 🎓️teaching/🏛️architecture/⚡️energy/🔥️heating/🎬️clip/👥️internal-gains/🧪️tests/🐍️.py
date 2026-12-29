"""🧪 Internal-gains content contracts: one metre for every piece, no cable through furniture, staffage inside its walls, casts and morph ids that exist."""

from __future__ import annotations

import importlib
import json
import re
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
CLIP = Path(__file__).resolve().parents[1]
SOURCE = CLIP / "🐍️.py"
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
MANIFEST = json.loads((Path(VISUALS.__file__).parent / "🧍️staffage" / "🔣️.json").read_text(encoding="utf-8"))["casts"]
GAINS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.👥️internal-gains.🐍️")


def _box(piece):
    return float(piece.get_left()[0]), float(piece.get_right()[0]), float(piece.get_bottom()[1]), float(piece.get_top()[1])


def _points(path):
    return np.asarray(path.points, dtype=float)


class OfficeMetreTest(unittest.TestCase):
    def test_office_is_five_metres_at_the_room_metre(self):
        case = CASES["office"]
        office = GAINS._office()
        metre = VISUALS.room_metre(case["clearHeightM"])
        self.assertAlmostEqual(office["room"]["w"] / metre, case["clearWidthM"], places=6)
        self.assertAlmostEqual(GAINS.OFFICE_METRE, metre, places=9)

    def test_lamp_height_follows_the_metre(self):
        case = CASES["office"]
        lamp = GAINS._pendant(GAINS._office(), "shared-lamp-off-winter")
        self.assertAlmostEqual(lamp.height / GAINS.OFFICE_METRE, case["lampHeightM"], delta=case["lampHeightTolerance"])
        text = SOURCE.read_text(encoding="utf-8")
        self.assertNotIn("unit=3.2", text)
        self.assertNotIn("B4_LAMP_UNIT", text)

    def test_every_piece_stands_inside_the_room(self):
        case = CASES["office"]
        office = GAINS._office()
        room = office["room"]
        pieces = {
            "worker": office["worker"]["group"], "shelf": office["shelf"], "server": GAINS._server(office, 0.0),
            "lamp": GAINS._pendant(office, "shared-lamp-off-winter"),
        }
        m = case["pieceMargin"]
        for name, piece in pieces.items():
            left, right, bottom, top = _box(piece)
            self.assertGreaterEqual(left, room["x_l"] - m, name)
            self.assertLessEqual(right, room["x_r"] + m, name)
            self.assertGreaterEqual(bottom, room["y_f"] - m, name)
            self.assertLessEqual(top, room["y_c"] + m, name)

    def test_pieces_do_not_overlap_each_other(self):
        office = GAINS._office()
        server = GAINS._server(office, 0.0)
        boxes = {"worker": _box(office["worker"]["group"]), "server": _box(server), "shelf": _box(office["shelf"])}
        names = sorted(boxes)
        for i, a in enumerate(names):
            for b in names[i + 1:]:
                self.assertTrue(boxes[a][1] <= boxes[b][0] or boxes[b][1] <= boxes[a][0], f"{a} overlaps {b}")


class CableKeepOutTest(unittest.TestCase):
    def test_no_cable_crosses_chair_legs_shelf_or_server(self):
        case = CASES["cables"]
        office = GAINS._office()
        server, socket = GAINS._server(office, 0.0), GAINS._socket(office)
        worker, shelf = _box(office["worker"]["group"]), _box(office["shelf"])
        y_f, metre = office["y_f"], GAINS.OFFICE_METRE
        desk_top = y_f + case["deskTopM"] * metre
        s_left, s_right, _b, s_top = _box(server)
        for path in GAINS._cables(office, server, socket):
            for x, y, _z in _points(path):
                self.assertFalse(shelf[0] <= x <= shelf[1] and y <= shelf[3], "cable through shelf")
                self.assertFalse(s_left + case["legClearance"] < x < s_right - case["legClearance"] and y < s_top, "cable through server")
                self.assertFalse(x < worker[1] - case["legClearance"] and y < desk_top - case["legClearance"], "cable under the desk where the person sits")

    def test_cables_end_at_the_devices(self):
        office = GAINS._office()
        server, socket = GAINS._server(office, 0.0), GAINS._socket(office)
        to_server, to_laptop = GAINS._cables(office, server, socket)
        self.assertLess(np.linalg.norm(_points(to_server)[-1][:2] - server.get_left()[:2]), 0.05)
        self.assertLess(np.linalg.norm(_points(to_laptop)[-1][:2] - office["worker"]["lap"][:2]), 0.15)
        self.assertLess(np.linalg.norm(_points(to_laptop)[0][:2] - socket["out"][:2]), 1e-6)


class WinterHouseStaffageTest(unittest.TestCase):
    def test_worker_sits_upstairs_and_everything_stands_on_its_floor(self):
        case = CASES["house"]
        house = GAINS.house_section(GAINS.B1_HOUSE_C, scale=GAINS.B1_HOUSE_SCALE)
        gains = GAINS._house_gains(house)
        for name, piece in gains["pieces"].items():
            left, right, bottom, top = _box(piece)
            level = gains["levels"][name]
            anchor = top if name == "lamp" else bottom
            self.assertAlmostEqual(anchor, level, delta=case["floorTolerance"], msg=name)
            self.assertGreaterEqual(left, house["x_l"] - case["wallMargin"], name)
            self.assertLessEqual(right, house["x_r"] + case["wallMargin"], name)
        upstairs = float(house["level_1"].get_top()[1])
        self.assertAlmostEqual(gains["levels"]["worker"], upstairs, places=6)
        self.assertGreater(gains["pieces"]["worker"].get_bottom()[1], gains["pieces"]["stander"].get_top()[1])

    def test_house_pieces_share_the_house_metre(self):
        house = GAINS.house_section(GAINS.B1_HOUSE_C, scale=GAINS.B1_HOUSE_SCALE)
        metre = VISUALS.room_metre(house["storey_height"])
        gains = GAINS._house_gains(house)
        self.assertAlmostEqual(gains["pieces"]["stander"].height / metre, 1.69, delta=0.05)
        self.assertAlmostEqual(gains["pieces"]["server"].height / metre, 0.45, delta=0.03)

    def test_context_is_drawn_at_the_house_metre(self):
        house = GAINS.house_section(GAINS.B1_HOUSE_C, scale=GAINS.B1_HOUSE_SCALE)
        metre = VISUALS.room_metre(house["storey_height"])
        context = GAINS._winter_context(house)
        self.assertAlmostEqual(context["walker"].height / metre, 1.69, delta=0.05)


class WindowFillsWallTest(unittest.TestCase):
    def test_office_window_spans_the_whole_wall(self):
        office = GAINS._office()
        room = office["room"]
        glass = room["windows"][0]["group"]
        self.assertGreaterEqual(glass.width, room["wall"] * CASES["window"]["minWallFraction"])


class InternalGainsNumbersTest(unittest.TestCase):
    def test_sum_and_density_match_numpy(self):
        case = CASES["gains"]
        parts = np.array([case["peopleW"], case["laptopW"], case["serverW"], case["lightW"]], dtype=float)
        self.assertEqual(GAINS.PHI_INT_W, float(np.sum(parts)))
        self.assertEqual(GAINS.PHI_INT_W, case["totalW"])
        self.assertEqual(GAINS.PHI_E_W, float(np.sum(parts[1:3])))
        self.assertAlmostEqual(GAINS.PHI_INT_W / (GAINS.ROOM_W_M * GAINS.ROOM_D_M), case["densityWPerM2"], places=9)
        self.assertEqual(GAINS.ROOM_W_M * GAINS.ROOM_D_M, case["floorAreaM2"])
        self.assertAlmostEqual(GAINS.PHI_P_W / GAINS.PHI_P_TOTAL_W, 2 / 3, places=6)
        self.assertEqual(GAINS.PHI_P_TOTAL_W, case["seatedTotalW"])

    def test_balance_bar_heights_follow_the_watts(self):
        self.assertAlmostEqual(GAINS.PHI_INT_W * GAINS.STACK_UNIT, 2.9, places=9)
        self.assertAlmostEqual(GAINS.PHI_P_W * GAINS.STACK_UNIT / (GAINS.PHI_L_W * GAINS.STACK_UNIT), 80 / 60, places=9)


class FloorPlanTest(unittest.TestCase):
    def setUp(self):
        self.case, self.unit = CASES["plan"], GAINS.B5_PLAN_UNIT
        self.plan = GAINS._plan(self.unit)
        self.floor = _box(self.plan["floor"])

    def test_every_piece_of_furniture_lies_inside_the_floor(self):
        left, right, bottom, top = self.floor
        slack = self.case["wallTolerance"]
        for index, piece in enumerate(self.plan["furniture"]):
            with self.subTest(piece=index):
                x0, x1, y0, y1 = _box(piece)
                self.assertGreaterEqual(x0, left - slack)
                self.assertLessEqual(x1, right + slack)
                self.assertGreaterEqual(y0, bottom - slack)
                self.assertLessEqual(y1, top + slack)

    def test_the_grid_leaves_the_area_label_free_and_covers_the_rest(self):
        left, right, bottom, top = self.floor
        label = VISUALS.math_label(self.case["labelTex"], [left + 1.4, bottom + 0.42, 0.0], size=GAINS.BODY_FONT_SIZE)
        x0, x1, y0, y1 = _box(label)
        margin, step = self.case["labelMargin"] - 1e-6, self.case["gridStepM"] * self.unit
        lines = [_box(line) for line in GAINS._plan_grid(self.plan["floor"], self.unit, label)]
        for a0, a1, b0, b1 in lines:
            self.assertTrue(a1 <= x0 - margin or a0 >= x1 + margin or b1 <= y0 - margin or b0 >= y1 + margin, (a0, a1, b0, b1))
        verticals, horizontals = [l for l in lines if l[1] - l[0] < 1e-6], [l for l in lines if l[3] - l[2] < 1e-6]
        self.assertEqual(len(verticals) + len(horizontals), len(lines))
        self.assertEqual({round((l[0] - left) / step) for l in verticals}, set(range(1, int(GAINS.ROOM_W_M))))
        self.assertEqual({round((l[2] - bottom) / step) for l in horizontals}, set(range(1, int(GAINS.ROOM_D_M))))
        crossed = [x for x in np.arange(left + step, right - 1e-6, step) if x0 - margin < x < x1 + margin]
        self.assertTrue(crossed)
        hidden = sum(top - bottom - sum(l[3] - l[2] for l in verticals if abs(l[0] - x) < 1e-6) for x in crossed)
        self.assertLessEqual(hidden, len(crossed) * (y1 - y0 + 2 * self.case["labelMargin"] + 1e-6))


class CastAndTransitionTest(unittest.TestCase):
    def test_every_cast_named_in_the_clip_is_in_the_manifest(self):
        prefixes = tuple(CASES["castPrefixes"])
        named = {c for c in re.findall(r'"([a-z0-9-]+)"', SOURCE.read_text(encoding="utf-8")) if c.startswith(prefixes)}
        self.assertTrue(named)
        self.assertEqual(sorted(c for c in named if c not in MANIFEST), [])

    def test_every_morph_transition_is_used_and_defined(self):
        defined = {t["id"] for t in json.loads((CLIP / "🔀️transitions" / "🔣️.json").read_text(encoding="utf-8"))["transitions"]}
        used = set(re.findall(r'"(heating\.internal-gains\.[a-z.-]+)"', SOURCE.read_text(encoding="utf-8")))
        self.assertEqual(defined, used)


if __name__ == "__main__":
    unittest.main()
