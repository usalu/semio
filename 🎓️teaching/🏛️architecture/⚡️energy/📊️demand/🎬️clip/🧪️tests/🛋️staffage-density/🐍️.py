"""🛋️ Demand-video rooms are lived in at true metres: upstairs furniture, residents, sofa and bar pulses stay inside the rooms, clear of flow paths and axes."""
from __future__ import annotations

import importlib.util
import json
import unittest
from pathlib import Path

import numpy as np
from manim import Indicate, Rectangle, VGroup

CASES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
CLIPS = next(path for path in Path(__file__).resolve().parents if path.name == "🎬️clip")
ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
CATALOG = {row["id"]: row for row in json.loads((ROOT / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json").read_text(encoding="utf-8"))["entries"]}
_LOADED = {}
SAFE_LEFT = CASES["safeLeft"]


def clip(name: str):
    if name not in _LOADED:
        spec = importlib.util.spec_from_file_location(f"demand_density_{abs(hash(name))}", CLIPS / name / "🐍️.py")
        _LOADED[name] = module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
    return _LOADED[name]


def box(mob):
    points = np.array([point[:2] for part in mob.family_members_with_points() for point in part.points])
    return points[:, 0].min(), points[:, 0].max(), points[:, 1].min(), points[:, 1].max()


def body(mob):
    """♨️ Bounds of a side-view radiator body — without the bracket and floor stub its cast draws inside the wall."""
    return float(mob.get_left()[0]), float(mob.get_right()[0]), float(mob.get_bottom()[1]), float(mob.get_top()[1])


class CatalogOracle(unittest.TestCase):
    def test_furniture_sizes_come_from_the_catalog(self):
        for key in ("bookshelf", "sofa"):
            with self.subTest(piece=key):
                row = CATALOG[CASES["catalog"][key]["asset"]]
                self.assertEqual(row["heightM"], CASES["catalog"][key]["heightM"])
                self.assertEqual(row["widthM"], CASES["catalog"][key]["widthM"])


class PrimaryEnergyDensity(unittest.TestCase):
    def test_upstairs_stands_inside_the_upper_storey_at_the_house_metre(self):
        pe, case = clip("🏭️primary-energy"), CASES["primaryEnergy"]["upstairs"]
        for scale in case["scales"]:
            with self.subTest(scale=scale):
                hs = pe._house(0.0, case["floorY"], scale)
                metre = pe.room_metre(hs["w_height"] / 2)
                floor = float(hs["level_1"].get_top()[1])
                shelf, reader = pe._upstairs(hs)
                s0, s1, sb, st = box(shelf)
                r0, r1, rb, rt = box(reader)
                self.assertAlmostEqual(sb, floor, delta=case["tolerance"])
                self.assertAlmostEqual(st - floor, CASES["catalog"]["bookshelf"]["heightM"] * metre, delta=case["tolerance"])
                self.assertAlmostEqual(s1 - s0, CASES["catalog"]["bookshelf"]["widthM"] * metre, delta=case["tolerance"])
                self.assertTrue(CASES["catalog"]["readerTopM"][0] <= (rt - floor) / metre <= CASES["catalog"]["readerTopM"][1])
                self.assertLessEqual(max(st, rt), floor + hs["w_height"] / 2)
                self.assertGreaterEqual(min(s0, r0), float(hs["x_l"]))
                self.assertLessEqual(max(s1, r1), float(hs["x_r"]))
                self.assertLessEqual(r1, s0 + 1e-9)

    def test_reference_beat_houses_clear_each_other_the_frame_and_the_bar(self):
        pe, case = clip("🏭️primary-energy"), CASES["primaryEnergy"]["beat4"]
        self.assertEqual((pe.G4, pe.S4), (case["ground"], case["scale"]))
        self.assertEqual((pe.XD, pe.XR, pe.SHIFT4), (case["design"], case["reference"], case["shift"]))
        design, reference = pe._house(pe.XD, pe.G4, pe.S4), pe._house(pe.XR, pe.G4, pe.S4)
        _, d1, _, _ = box(design["group"])
        r0, r1, _, top = box(reference["group"])
        self.assertGreaterEqual(r0 - d1, case["minGap"])
        self.assertGreaterEqual(float(design["bottom_left"][0]) - case["arrowOffset"], SAFE_LEFT)
        self.assertLessEqual(top + case["dimsRise"], pe.SAFE_TOP)
        self.assertGreater(case["barLeft"] + case["shift"] - case["barHalfWidth"], r1)

    def test_intro_house_stays_under_the_top_limit(self):
        pe = clip("🏭️primary-energy")
        source = (CLIPS / "🏭️primary-energy" / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn(CASES["primaryEnergy"]["beat1"]["line"], source)
        hs = pe._house(0.75, -1.15, 0.95)
        self.assertLessEqual(box(hs["group"])[3] + 0.25, pe.SAFE_TOP)


class RecapDensity(unittest.TestCase):
    def test_residents_live_left_of_the_loss_paths_inside_the_house(self):
        recap, case = clip("🔁️recap"), CASES["recap"]
        for scale in case["scales"]:
            with self.subTest(scale=scale):
                H = recap._home(np.array(case["center"]), scale)
                person, heater, shelf, reader = recap._residents(H)
                start = float(recap._paths(H)["wall"][0].get_start()[0])
                for piece in (shelf, reader):
                    x0, x1, y0, y1 = box(piece)
                    self.assertGreaterEqual(x0, H["hs"]["x_l"])
                    self.assertLessEqual(x1, start - case["pathClearance"])
                    self.assertAlmostEqual(y0, H["mid_y"], delta=0.03)
                    self.assertLessEqual(y1, H["top_y"])
                self.assertAlmostEqual(body(heater)[0], H["hs"]["x_l"], delta=0.05)
                for x0, x1, y0, y1 in (box(person), body(heater)):
                    self.assertGreaterEqual(x0, H["hs"]["x_l"])
                    self.assertLessEqual(x1, H["hs"]["x_r"])
                    self.assertAlmostEqual(y0, H["floor_y"], delta=0.03)
                    self.assertLessEqual(y1 - H["floor_y"], recap._metre(H) * 1.9)


class DemandPowerDensity(unittest.TestCase):
    def test_furniture_stays_left_of_the_wall_loss_paths(self):
        power, case = clip("⚡️demand-power"), CASES["demandPower"]
        house = power._heated_house(np.array(case["center"]), case["scale"])
        sofa, shelf, reader = power._furniture(house)
        start = float(house["wall_paths"][0].get_start()[0])
        hs = house["hs"]
        for piece, floor in ((sofa, house["floors"][0]), (shelf, float(hs["level_1"].get_top()[1])), (reader, float(hs["level_1"].get_top()[1]))):
            x0, x1, y0, y1 = box(piece)
            self.assertGreaterEqual(x0, float(hs["x_l"]))
            self.assertLessEqual(x1, start - case["pathClearance"])
            self.assertAlmostEqual(y0, floor, delta=0.03)
        metre = power.room_metre(house["storey"])
        self.assertAlmostEqual(box(sofa)[3] - house["floors"][0], CASES["catalog"]["sofa"]["heightM"] * metre, delta=0.03)

    def test_left_notes_fit_between_the_frame_limit_and_the_eave(self):
        power, case = clip("⚡️demand-power"), CASES["demandPower"]
        house = power._heated_house(np.array(case["center"]), case["scale"])
        wide = Rectangle(width=case["noteWidth"], height=0.3)
        power._left_note(wide, house["hs"], 1.3)
        x0, x1, _, _ = box(wide)
        self.assertGreaterEqual(x0, power.SAFE_LEFT)
        self.assertLessEqual(x1, float(house["hs"]["eave_left"][0]))


class PracticeDensity(unittest.TestCase):
    def test_every_room_holds_a_shelf_and_an_occupant_between_the_radiator_pipes_and_the_thermometer(self):
        practice, case = clip("🧪️practice"), CASES["practice"]
        row = practice._room_row(case["left"], case["width"], case["count"], case["cy"], case["height"])
        xs = [case["left"] + case["width"] * (i + 0.5) for i in range(case["count"])]
        floor, clear = row["floor_top"], row["ceil_bottom"] - row["floor_top"]
        pieces = list(practice._residents(xs, floor, clear))
        metre = practice.room_metre(clear)
        for k, x in enumerate(xs):
            shelf, person = box(pieces[2 * k]), box(pieces[2 * k + 1])
            radiator = body(practice._heater(floor, clear, x + practice.RAD_DX))
            inner = (case["left"] + k * case["width"] + row["t"] / 2, case["left"] + (k + 1) * case["width"] - row["t"] / 2)
            self.assertAlmostEqual(radiator[0], inner[0], delta=case["wallGap"])
            self.assertLess(radiator[1], x + practice.RETURN_DX)
            self.assertLess(practice.RETURN_DX, practice.SUPPLY_DX)
            self.assertGreaterEqual(shelf[0], x + practice.SUPPLY_DX)
            self.assertLessEqual(shelf[1], person[0])
            self.assertLessEqual(person[1], x + case["thermometerDx"] - case["thermometerHalf"])
            self.assertTrue(inner[0] <= shelf[0] and person[1] <= inner[1])
            self.assertAlmostEqual(shelf[3] - floor, CASES["catalog"]["bookshelf"]["heightM"] * metre, delta=0.03)
            self.assertLess(person[3] - floor, clear)


class SystemLossesDensity(unittest.TestCase):
    def test_sofa_sits_between_the_radiator_and_the_occupant(self):
        losses, case = clip("♨️system-losses"), CASES["systemLosses"]
        plant = losses._plant()
        room = plant["room"]
        sofa, person, radiator = box(plant["sofa"]), box(plant["person"]), box(plant["radiator"])
        self.assertGreaterEqual(sofa[0], radiator[1])
        self.assertLessEqual(sofa[1], person[0] + case["gap"])
        self.assertLessEqual(sofa[1], room["x_r"])
        self.assertAlmostEqual(sofa[3] - room["y_f"], CASES["catalog"]["sofa"]["heightM"] * losses.room_metre(room["h"]), delta=0.03)


class BarPulseAnchor(unittest.TestCase):
    def test_pulse_lights_the_bars_up_without_moving_them_off_month_or_axis(self):
        regulations, case = clip("⚖️regulations"), CASES["regulations"]
        bars = VGroup(*[Rectangle(width=case["width"], height=h).move_to(np.array([case["x0"] + i * case["pitch"], case["baseline"] + h / 2, 0.0]))
                        for i, h in enumerate(case["heights"])])
        before = [box(bar) for bar in bars]
        pulse = regulations.BarPulse(bars, color="#FFFFFF")
        pulse.begin()
        for alpha in case["alphas"]:
            pulse.interpolate(alpha)
            for bar, bounds in zip(bars, before):
                np.testing.assert_allclose(box(bar), bounds, atol=1e-9)
                self.assertGreaterEqual(box(bar)[2], case["baseline"] - 1e-9)
        centred = Indicate(bars, scale_factor=case["scale"]).create_target()
        self.assertLess(box(centred)[2], case["baseline"] - 1e-3)


if __name__ == "__main__":
    unittest.main()
