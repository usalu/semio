"""🧪 Conduction graphics: the temperature field of two bricks, the lattice motion, the wall numbers, the furnished envelope house and the R graph."""

import importlib
import json
import sys
import unittest
from pathlib import Path

import numpy as np

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
CASES = json.loads(Path(__file__).with_name("🔣️graphics.json").read_text(encoding="utf-8"))
CONDUCTION = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip.🧱️conduction.🐍️")
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
LAMBDA = CONDUCTION.LAMBDA_INSULATION


def finite_difference(s: float, cells: int) -> np.ndarray:
    """🔢 Explicit finite-difference heat equation on the two bricks with insulated ends, in the time that matches the series at ``s``."""
    x = (np.arange(cells) + 0.5) * 2.0 / cells
    theta = np.where(x < 1.0, 40.0, 0.0)
    dx = 2.0 / cells
    total = 4.0 * CONDUCTION.DIFFUSION_RATE * s / np.pi ** 2
    steps = int(np.ceil(total / (0.4 * dx * dx)))
    dt = total / steps
    for _ in range(steps):
        padded = np.concatenate([[theta[0]], theta, [theta[-1]]])
        theta = theta + dt / dx ** 2 * (padded[2:] - 2 * theta + padded[:-2])
    return theta


class BrickPair(unittest.TestCase):
    def test_series_matches_finite_difference(self):
        case = CASES["brickPair"]
        x = (np.arange(case["cells"]) + 0.5) * 2.0 / case["cells"]
        for s in case["times"]:
            with self.subTest(s=s):
                reference = finite_difference(s, case["cells"])
                np.testing.assert_allclose(CONDUCTION._brick_theta(x, s), reference, atol=case["profileTolerance"])
                self.assertAlmostEqual(CONDUCTION._brick_mean(s), float(reference[x < 1.0].mean()), delta=case["meanTolerance"])

    def test_energy_is_conserved_and_both_bricks_end_at_twenty_degrees(self):
        case = CASES["brickPair"]
        self.assertAlmostEqual(CONDUCTION._brick_mean(0.0), 40.0, delta=0.05)
        for s in case["times"]:
            x = np.linspace(0.0, 2.0, 400)
            self.assertAlmostEqual(float(CONDUCTION._brick_theta(x, s).mean()), 20.0, delta=0.05)
        self.assertAlmostEqual(CONDUCTION._brick_mean(1.0), 20.0, delta=case["equilibriumTolerance"])

    def test_pair_paints_the_field_it_is_given(self):
        from manim import ValueTracker

        tau = ValueTracker(0.0)
        pair = CONDUCTION._brick_pair(np.array([0.0, 0.0, 0.0]), 3.0, 1.0, tau)
        cold, hot = pair["cells"][-1].get_fill_color(), pair["cells"][0].get_fill_color()
        self.assertNotEqual(cold.to_hex(), hot.to_hex())
        tau.set_value(1.0)
        pair["cells"].update(0)
        np.testing.assert_allclose(pair["cells"][0].get_fill_color().to_rgb(), pair["cells"][-1].get_fill_color().to_rgb(), atol=0.01)


class Lattice(unittest.TestCase):
    def test_atoms_follow_the_vibration_of_their_heat(self):
        from manim import ValueTracker

        case = CASES["lattice"]
        clock = ValueTracker(0.0)
        lattice = CONDUCTION._lattice(np.array(case["xs"]), case["ys"], clock, cuts=[1, 3])
        lattice["state"]["heat"] = lambda x: np.full_like(x, case["heat"])
        grid = np.array([[x, y] for y in case["ys"] for x in case["xs"]])
        phase = np.array([r * 1.3 + c * 2.7 for r in range(len(case["ys"])) for c in range(len(case["xs"]))])
        amp, freq = 0.012 + 0.065 * case["heat"], 8.0 + 16.0 * case["heat"]
        previous = None
        atoms = [dot for group in lattice["atoms"] for dot in group]
        for frame in range(int(case["fps"] * case["seconds"])):
            t = frame / case["fps"]
            clock.set_value(t)
            lattice["driver"].update(0)
            drawn = np.array([d.get_center()[:2] for d in atoms])
            expected = grid + np.stack([amp * np.sin(freq * t + phase), amp * np.cos(freq * t * 1.3 + phase * 0.7)], axis=1)
            np.testing.assert_allclose(np.array(sorted(map(tuple, np.round(drawn, 5)))), np.array(sorted(map(tuple, np.round(expected, 5)))), atol=1e-4)
            if previous is not None:
                self.assertLess(np.linalg.norm(drawn - previous, axis=1).max(), case["maxStepPerFrame"])
            previous = drawn


class WallNumbers(unittest.TestCase):
    def test_u_values_and_heat_flows_match_the_narration(self):
        case = CASES["walls"]
        for (_name, layers), u, q in zip(CONDUCTION.WALLS, case["u"], case["q"]):
            thickness = np.array([d for _n, d, _l, _c in layers])
            conductivity = np.array([l for _n, _d, l, _c in layers])
            r_total = CONDUCTION.R_SI + float(np.sum(thickness / conductivity)) + CONDUCTION.R_SE
            self.assertAlmostEqual(round(1.0 / r_total, 2), u)
            self.assertAlmostEqual(u * case["area"] * case["deltaTheta"], q)
            self.assertAlmostEqual(CONDUCTION._u_value(layers), u)


class EnvelopeHouse(unittest.TestCase):
    def setUp(self):
        col = {name: color for name, _a, _u, _t, color in CONDUCTION.ENVELOPE}
        self.house = CONDUCTION._envelope_house(*CONDUCTION.ENVELOPE_HOUSE, col)

    def test_transmission_sum(self):
        flows = np.array([a * u * dt for _n, a, u, dt, _c in CONDUCTION.ENVELOPE])
        self.assertAlmostEqual(float(flows.sum()), CASES["envelope"]["sumW"], delta=1.0)
        self.assertAlmostEqual(CONDUCTION.PHI_T, float(flows.sum()))

    def test_house_fills_the_free_band_left_of_the_table(self):
        case = CASES["envelope"]
        group = self.house["group"]
        self.assertGreaterEqual(group.get_left()[0], case["safeLeft"])
        self.assertLessEqual(group.get_right()[0], -1.9)
        self.assertGreaterEqual(group.get_bottom()[1], case["soilBottomMin"])
        self.assertLessEqual(group.get_top()[1], case["topMax"])
        self.assertGreater(group.height, 3.6)

    def test_intro_slide_keeps_the_house_inside_the_frame(self):
        case = CASES["envelope"]
        group = self.house["group"]
        self.assertLessEqual(group.get_right()[0] + CONDUCTION.ENVELOPE_SLIDE, case["safeRight"])

    def test_furniture_stands_on_its_floor_inside_the_walls(self):
        house = self.house
        for piece, floor in zip(house["pieces"], (house["y_f"], float(house["level_1"].get_top()[1]))):
            self.assertAlmostEqual(piece.get_bottom()[1], floor, delta=0.03)
            self.assertGreaterEqual(piece.get_left()[0], house["x_l"])
            self.assertLessEqual(piece.get_right()[0], house["x_r"])
        radiator = house["radiator"]
        self.assertAlmostEqual(radiator.get_bottom()[1], house["y_f"], delta=0.03)
        self.assertAlmostEqual(radiator.get_left()[0], house["x_l"], delta=0.03)

    def test_front_door_is_two_metres_high(self):
        metre = VISUALS.room_metre(self.house["storey_height"])
        self.assertAlmostEqual((self.house["door_top"] - self.house["y_f"]) / metre, 2.1, delta=0.01)

    def test_soil_lies_directly_under_the_floor_slab(self):
        soil = self.house["soil"][0]
        self.assertAlmostEqual(soil.get_top()[1], self.house["floor"].get_bottom()[1], delta=0.01)


class EnvelopeSheet(unittest.TestCase):
    """📐 The formula box of the envelope scene is measured against its real neighbours in every clause and both languages."""

    def setUp(self):
        self.case = CASES["envelopeSheet"]
        _row, self.box, self.items = CONDUCTION._envelope_panel()

    def test_box_clears_every_caption(self):
        for language in self.case["languages"]:
            clauses = {key: {"en": en, "de": de}[language] for key, en, de in CONDUCTION.Beat5_Gebaeudehuelle.NARRATION}
            for key in self.case["boxClauses"]:
                with self.subTest(language=language, clause=key):
                    caption = VISUALS.caption_bar(clauses[key])
                    self.assertGreaterEqual(self.box.get_bottom()[1] - caption.get_top()[1], self.case["minGap"])

    def test_box_clears_house_soil_and_its_heat_arrows(self):
        col = {name: color for name, _a, _u, _t, color in CONDUCTION.ENVELOPE}
        house = CONDUCTION._envelope_house(*CONDUCTION.ENVELOPE_HOUSE, col)
        lowest = min(house["group"].get_bottom()[1], house["furniture"].get_bottom()[1])
        self.assertGreaterEqual(lowest - self.box.get_top()[1], self.case["minGap"])
        arrow_tip = float(house["bottom_left"][1]) - 0.1 - CONDUCTION.SOIL_FLOW
        self.assertGreater(arrow_tip, house["soil"][0].get_bottom()[1])

    def test_box_clears_sum_row_and_stack(self):
        size = CONDUCTION.LABEL_FONT_SIZE
        total = VISUALS.math_label(CONDUCTION.label_number(CONDUCTION.PHI_T), np.array([0.0, CONDUCTION.ENVELOPE_SUM_Y - 0.07, 0.0]), size=size)
        name = CONDUCTION.body_text("Summe", font_size=size, color="#FFFFFF").move_to(np.array([0.0, CONDUCTION.ENVELOPE_SUM_Y, 0.0]))
        lowest = min(total.get_bottom()[1], name.get_bottom()[1], CONDUCTION.ENVELOPE_STACK_BASE)
        self.assertGreaterEqual(lowest - self.box.get_top()[1], self.case["minGap"])

    def test_rows_keep_their_pitch(self):
        pitches = -np.diff(CONDUCTION.ENVELOPE_ROW_YS)
        self.assertGreaterEqual(pitches.min(), self.case["minRowPitch"])
        self.assertAlmostEqual(pitches.min(), pitches.max())

    def test_ring_frames_its_term_without_touching_the_neighbours(self):
        """🎯 The ring around the temperature difference stays clear of the product dot and the closing bracket."""
        row, _box, items = CONDUCTION._envelope_panel()
        ring = CONDUCTION.highlight_param(items, "dt")
        inside = set(map(id, items["dt"].get_family()))
        others = [part for part in row.family_members_with_points() if id(part) not in inside]
        self.assertGreater(len(others), 0)
        gap = min(max(part.get_left()[0] - ring.get_right()[0], ring.get_left()[0] - part.get_right()[0]) for part in others)
        self.assertGreaterEqual(gap, CASES["envelopeSheet"]["minRingGap"])


class RGraph(unittest.TestCase):
    def test_line_runs_through_one_and_two_thicknesses(self):
        case = CASES["rGraph"]
        graph = CONDUCTION._r_graph(np.array([2.2, -0.7, 0.0]), 4.3, 2.5)
        points = np.array([graph["pt"](d, d / LAMBDA)[:2] for d in case["d"]])
        reference = np.array([graph["pt"](d, r)[:2] for d, r in zip(case["d"], case["r"])])
        np.testing.assert_allclose(points, reference, atol=case["tolerance"])
        slope = np.polyfit(case["d"], [d / LAMBDA for d in case["d"]], 1)[0]
        self.assertAlmostEqual(slope, 1.0 / LAMBDA, places=6)
        end = graph["curve"](case["d"][1]).get_end()
        np.testing.assert_allclose(end[:2], reference[1], atol=case["tolerance"])


class ResistanceWall(unittest.TestCase):
    def test_every_station_has_one_label_and_the_layers_keep_their_proportion(self):
        case = CASES["resistanceWall"]
        layers = CONDUCTION.WALLS[1][1]
        wall = CONDUCTION._resistance_wall(layers, np.zeros(3), case["perMetre"], case["height"])
        self.assertEqual(len(wall["tags"]), len(layers) + 2)
        widths = np.diff(wall["edges"])[1:-1]
        np.testing.assert_allclose(widths, [d * case["perMetre"] for _n, d, _l, _c in layers], atol=1e-9)
        labels = [tag[1] for tag in wall["tags"]]
        for a, b in zip(labels, labels[1:]):
            self.assertGreater(b.get_left()[0] - a.get_right()[0], case["minGap"])


class Pores(unittest.TestCase):
    def test_pores_lie_inside_the_panel_and_the_roll_inside_the_cavity(self):
        pores = CONDUCTION._pore_pair()
        cavity = pores["moving"][4]
        self.assertGreater(pores["roll"].get_left()[0], cavity.get_left()[0])
        self.assertLess(pores["roll"].get_right()[0], cavity.get_right()[0])
        panel = pores["still"][0]
        for hole in pores["still"][4]:
            self.assertGreater(hole.get_left()[0], panel.get_left()[0])
            self.assertLess(hole.get_right()[0], panel.get_right()[0])


class Tile(unittest.TestCase):
    def test_layer_strips_are_as_long_as_the_layers_are_thick(self):
        case = CASES["slab"]
        layers = CONDUCTION.WALLS[1][1]
        depth = np.array([0.95, 0.55, 0.0])
        tile = CONDUCTION._slab(np.array([0.0, 0.0, 0.0]), 2.0, depth, layers)
        thickness = np.array([d for _n, d, _l, _c in layers])
        lengths = np.array([np.linalg.norm(strip.get_vertices()[3] - strip.get_vertices()[0]) for strip in tile[1]])
        np.testing.assert_allclose(lengths / lengths.sum(), thickness / thickness.sum(), atol=case["tolerance"])
        self.assertAlmostEqual(float(lengths.sum()), float(np.linalg.norm(depth)), places=5)


class LayerDetail(unittest.TestCase):
    def test_masonry_shows_nothing_and_wool_only_air_pockets(self):
        case = CASES["layerDetail"]
        self.assertEqual(len(CONDUCTION._layer_detail("Vollziegel", (0.0, case["width"], 0.0, case["height"]), case["perMetre"])), 0)
        self.assertNotIn("layer_texture", Path(CONDUCTION.__file__).read_text(encoding="utf-8"))
        wool = CONDUCTION._layer_detail(CONDUCTION.tr("Insulation", "Dämmung"), (0.0, 0.5, 0.0, case["height"]), case["perMetre"])
        self.assertGreater(len(wool[0]), 0)
        self.assertTrue(all(type(m).__name__ == "Circle" for m in wool[0]))
        self.assertEqual(len(CONDUCTION._layer_detail("Innenputz", (0.0, 0.1, 0.0, 1.0), 4.0)), 0)


class Slide(unittest.TestCase):
    def test_group_ends_exactly_one_delta_away_and_keeps_its_clip(self):
        from manim import Square, VGroup

        case = CASES["slide"]
        clip = CONDUCTION.staffage_motion("shared-radiator-thermostat", unit=0.5, rate=1.0)
        group = VGroup(Square(), clip)
        start, members = group.get_center().copy(), len(group.get_family())
        animation = VISUALS.slide_animation(group, np.array(case["delta"]))
        animation.begin()
        positions = []
        for alpha in case["alphas"]:
            animation.interpolate(alpha)
            positions.append(group.get_center()[0] - start[0])
        animation.finish()
        np.testing.assert_allclose(group.get_center() - start, case["delta"], atol=1e-6)
        self.assertTrue(all(b <= a + 1e-9 for a, b in zip(positions, positions[1:])))
        self.assertEqual(len(group.get_family()), members)
        self.assertIsNone(getattr(animation, "pose_target", None))


if __name__ == "__main__":
    unittest.main()
