"""🧪 Architectural section drawings and dimensions against Manim geometry."""

from __future__ import annotations

import importlib
import json
import unittest
from pathlib import Path

import numpy as np

VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))


class ArchitectureTest(unittest.TestCase):
    def test_house_material_has_real_wall_thickness_and_closed_fills(self):
        case = CASES["house"]
        house = VISUALS.house_section()
        self.assertAlmostEqual(house["wall_right"].width, case["wall"])
        ratio = house["wall_right"].width / case["storey"]
        self.assertTrue(case["wall_to_storey"][0] <= ratio <= case["wall_to_storey"][1])
        for group in (house["walls"], house["roof"]):
            for part in group.get_family():
                if len(getattr(part, "points", [])):
                    self.assertTrue(part.is_closed())
                    self.assertGreater(part.get_fill_opacity(), 0.5)

    def test_wall_tops_follow_the_roof_underside_across_full_thickness(self):
        case = CASES["house"]
        house = VISUALS.house_section()
        slope = case["roof_rise"] / (house["w_width"] / 2 + case["eave"])
        expected = house["y_c"] + slope * (case["eave"] + case["wall"]) - case["roof_depth"]
        self.assertAlmostEqual(house["roof_wall_top"], expected)
        self.assertGreater(house["roof_wall_top"], house["y_c"])
        for wall in (house["walls"][0][-1], house["wall_right"]):
            self.assertAlmostEqual(wall.get_top()[1], expected)

    def test_house_material_raster_has_no_roof_wall_air_gap(self):
        from manim import Camera, VGroup
        from scipy.ndimage import label

        case = CASES["house"]
        house = VISUALS.house_section()
        material = VGroup(house["floor"], house["walls"], house["roof"]).copy()
        camera = Camera(pixel_width=1200, pixel_height=1200, frame_height=4.8, frame_width=4.8,
                        frame_center=np.array([0, 0.5, 0]), background_color=VISUALS.P_DEEP_DARK)
        camera.capture_mobjects([material])
        mask = np.asarray(camera.get_image())[:, :, 0] > 100
        _, components = label(mask)
        self.assertEqual(components, case["material_components"])
        slope = case["roof_rise"] / (house["w_width"] / 2 + case["eave"])
        for side in (-1, 1):
            for inward in (0.035, 0.07, 0.105):
                x = side * (house["w_width"] / 2 - inward)
                roof_bottom = house["y_c"] + slope * (case["eave"] + inward) - case["roof_depth"]
                for y in np.linspace(house["y_c"] - 0.02, roof_bottom + 0.02, 15):
                    column = int(round((x / 4.8 + 0.5) * 1200))
                    row = int(round((0.5 - (y - 0.5) / 4.8) * 1200))
                    self.assertTrue(mask[row, column], f"Air gap at roof-wall joint {(x, y)}")

    def test_room_material_meets_at_corners_without_gaps(self):
        case = CASES["room"]
        room = VISUALS.room_section([0, 0, 0], w=case["width"], h=case["height"], wall=case["wall"], slab=case["slab"])
        self.assertAlmostEqual(room["floor"].get_top()[1], room["wall_r"].get_bottom()[1])
        self.assertAlmostEqual(room["ceiling"].get_bottom()[1], room["wall_r"].get_top()[1])
        self.assertAlmostEqual(room["wall_lo"].get_right()[0], room["x_l"])
        for part in room["shell"].get_family():
            if len(getattr(part, "points", [])):
                self.assertTrue(all(np.allclose(contour[0], contour[-1]) for contour in part.get_subpaths()))
                self.assertGreater(part.get_fill_opacity(), 0.5)

    def test_open_window_uses_oblique_projection_and_follows_section_transform(self):
        case = CASES["window"]
        window = VISUALS.window_glyph(case["x"], case["sill"], case["lintel"], depth=case["depth"])
        window["group"].scale(1.4).shift(np.array([0.8, -0.2, 0]))
        animation = VISUALS.open_window(window)
        self.assertIs(animation.mobject, window["sash"])
        target = animation.pose_target[0]
        vertices = target.get_vertices()
        near = np.linalg.norm(vertices[3] - vertices[0])
        far = np.linalg.norm(vertices[2] - vertices[1])
        self.assertTrue(case["far_edge_height_ratio"][0] <= far / near <= case["far_edge_height_ratio"][1])
        self.assertGreater(target.width, window["sash"].width * 4)
        self.assertAlmostEqual(vertices[0][0], window["sash"][0].get_vertices()[0][0])


    def test_window_closing_and_reopening_use_the_same_hinge(self):
        case = CASES["window"]
        window = VISUALS.window_glyph(case["x"], case["sill"], case["lintel"], depth=case["depth"])
        closed = window["reference"].get_vertices().copy()
        for fraction in (1, 0.35, 0, 0.7):
            target = VISUALS.window_opening(window, fraction=fraction)
            np.testing.assert_allclose(target[0].get_vertices()[0], closed[0])
            window["sash"].become(target)
        np.testing.assert_allclose(VISUALS.window_opening(window, fraction=0)[0].get_vertices(), closed)
        tilted = VISUALS.window_opening(window, tilt=True)[0].get_vertices()
        np.testing.assert_allclose(tilted[:2], closed[:2])
        self.assertGreater(tilted[3][0], closed[3][0])
        self.assertLess(tilted[3][1], closed[3][1])

    def test_house_windows_flush_outer_leaf_with_joinery(self):
        case = CASES["house_window_outer"]
        house = VISUALS.house_section(scale=case["scale"])
        outer = house["bottom_left"][0]
        for window in house["windows"]:
            self.assertAlmostEqual(window["outer"], outer, delta=case["outer_tolerance"])
            self.assertGreaterEqual(len(window["joinery"]), case["min_joinery"])
            self.assertGreaterEqual(len(window["sash"][1]), case["min_muntins"])
            xs = [v[0] for v in window["sash"][0].get_vertices()]
            self.assertAlmostEqual(min(xs), outer, delta=case["outer_tolerance"])
            self.assertGreaterEqual(float(window["sash"][0].get_stroke_width()), case["min_sash_stroke"])
            if case.get("joineryMatchesSash"):
                sash_color = window["sash"][0].get_stroke_color()
                for line in window["joinery"]:
                    self.assertEqual(line.get_stroke_color(), sash_color)


    def test_room_windows_outer_leaf_cyan(self):
        room = VISUALS.room_section([0.0, 0.0, 0.0], w=4.0, h=2.5, wall=0.24, window=(0.3, 0.85))
        window = room["windows"][0]
        outer = room["x_l"] - room["wall"]
        xs = [v[0] for v in window["sash"][0].get_vertices()]
        self.assertAlmostEqual(min(xs), outer, delta=1e-9)
        self.assertEqual(window["sash"][0].get_stroke_color(), window["joinery"][0].get_stroke_color())
        self.assertGreaterEqual(len(window["joinery"]), 4)

    def test_both_room_walls_have_apertures_when_requested(self):
        room = VISUALS.room_section([0, 0, 0], window_side="both")
        self.assertIsNotNone(room["right_glass"])
        self.assertEqual(len(room["wall_l"]), 2)
        self.assertEqual(len(room["wall_r"]), 2)
        for side in (room["wall_l"], room["wall_r"]):
            self.assertAlmostEqual(side[0].get_top()[1], room["win_lo"])
            self.assertAlmostEqual(side[1].get_bottom()[1], room["win_hi"])
        self.assertEqual(len(room["windows"]), 2)
        self.assertAlmostEqual(room["windows"][0]["outer"], room["glass_x"] - room["wall"] / 2)
        self.assertAlmostEqual(room["windows"][1]["outer"], room["right_glass_x"] + room["wall"] / 2)




class WindowSectionDetailTest(unittest.TestCase):
    def window(self, inward):
        case = CASES["window_section_detail"]
        return case, VISUALS.window_glyph(case["x"], case["sill"], case["lintel"], depth=case["depth"], wall=case["wall"], inward=inward)

    def test_spacers_sit_exactly_between_the_two_panes_with_the_oracle_area(self):
        from scipy.spatial import ConvexHull

        for inward in (1, -1):
            case, window = self.window(inward)
            panes = sorted(line.get_start()[0] for line in window["sash"][1])
            height = case["lintel"] - case["sill"]
            rail = min(0.05, height * case["rail_to_height"])
            seal = window["sash"][2]
            self.assertEqual(len(seal), case["seal_parts"])
            spacer = seal[0]
            xs = sorted(v[0] for v in spacer.get_vertices())
            np.testing.assert_allclose([xs[0], xs[-1]], panes, atol=1e-9)
            span = height - 2 * rail
            expected = (panes[1] - panes[0]) * span * window["spacer_span"][1]
            self.assertAlmostEqual(ConvexHull(np.array(spacer.get_vertices())[:, :2]).volume, expected, places=9)
            self.assertAlmostEqual(window["spacer_span"][1] * span, rail * case["spacer_height_to_rail"], places=9)

    def test_frame_rails_are_three_chamber_profiles_inside_the_wall_without_protruding_parts(self):
        for inward in (1, -1):
            case, window = self.window(inward)
            self.assertEqual(len(window["rails"]), case["rails_parts"])
            for part in window["group"].get_family():
                if len(getattr(part, "points", [])) and part not in window["reveal"].get_family():
                    depth = (np.array(part.get_all_points())[:, 0] - window["outer"]) * inward
                    self.assertGreaterEqual(depth.min(), -1e-9)
                    self.assertLessEqual(depth.max(), case["wall"] + 1e-9)

    def test_opened_sash_carries_its_spacers_rails_and_gas_cavity_along(self):
        case, window = self.window(1)
        opened = VISUALS.window_opening(window, fraction=case["opened_fraction"])
        self.assertEqual(len(opened), len(window["sash"]))
        for index, expected in ((2, case["seal_parts"]), (3, case["sash_rail_parts"])):
            self.assertEqual(len(opened[index]), expected)
            self.assertEqual(len(window["sash"][index]), expected)
            moved = max(np.linalg.norm(m.get_center() - c.get_center()) for m, c in zip(opened[index], window["sash"][index]))
            self.assertGreater(moved, 0.05)
        pane_closed, pane_open = window["sash"][4], opened[4]
        self.assertGreater(np.linalg.norm(pane_open.get_center() - pane_closed.get_center()), 0.05)
        glass = sorted(line.get_start()[0] for line in window["sash"][1])
        cavity = sorted(v[0] for v in pane_closed.get_vertices())
        np.testing.assert_allclose([cavity[0], cavity[-1]], glass, atol=1e-9)

    def test_sash_sits_between_two_fixed_frame_rails(self):
        for inward in (1, -1):
            case, window = self.window(inward)
            height = case["lintel"] - case["sill"]
            rail = min(0.05, height * case["rail_to_height"])
            ys = sorted(v[1] for v in window["reference"].get_vertices())
            self.assertAlmostEqual(ys[0], case["sill"] + rail)
            self.assertAlmostEqual(ys[-1], case["lintel"] - rail)
            fixed = [part.get_bottom()[1] for part in window["rails"] if part.get_fill_opacity() == 0.2]
            self.assertAlmostEqual(min(fixed), case["sill"])
            self.assertAlmostEqual(max(fixed) + rail, case["lintel"])

    def test_cloud_trail_starts_at_an_explicit_point_when_given(self):
        from manim import Rectangle

        frame = Rectangle(width=4, height=1)
        default = VISUALS.cloud_trail(frame, [0, -3, 0], n=3)
        from_corner = VISUALS.cloud_trail(frame, [0, -3, 0], n=3, start=frame.get_corner([-1, -1, 0]))
        self.assertLess(default[0].get_center()[0] ** 2, 1e-12)
        self.assertLess(from_corner[0].get_center()[0], -0.4)


class ConstructionLayersTest(unittest.TestCase):
    def expected(self, low, high, layers, forward):
        total, share, out = high - low, 0.0, []
        for _, part in layers[:-1]:
            share += part
            at = low + share * total if forward else high - share * total
            if min(at - low, high - at) >= VISUALS.MIN_LAYER_LINE:
                out.append(at)
        return sorted(out)

    def test_every_construction_adds_up(self):
        for layers in (VISUALS.WALL_LAYERS, VISUALS.FLOOR_LAYERS, VISUALS.ROOF_LAYERS, VISUALS.PARTITION_LAYERS):
            self.assertAlmostEqual(sum(share for _, share in layers), 1.0)

    def test_layers_are_boundary_lines_only_at_the_oracle_positions_from_either_face(self):
        bounds = (-1.0, -0.64, 0.0, 2.5)
        for inner, forward in (("left", True), ("right", False)):
            drawing = VISUALS.construction_layers(bounds, VISUALS.WALL_LAYERS, inner)
            self.assertTrue(all(getattr(part, "_construction", False) for part in drawing))
            xs = sorted(float(part.get_start()[0]) for part in drawing)
            np.testing.assert_allclose(xs, self.expected(bounds[0], bounds[1], VISUALS.WALL_LAYERS, forward), atol=1e-9)
            for part in drawing:
                np.testing.assert_allclose([part.get_start()[0], part.get_end()[0]], [part.get_start()[0]] * 2)
                self.assertAlmostEqual(part.get_start()[1], bounds[2])
                self.assertAlmostEqual(part.get_end()[1], bounds[3])
        slab = VISUALS.construction_layers((-3.0, 3.0, -0.3, 0.0), VISUALS.FLOOR_LAYERS, "top")
        ys = sorted(float(part.get_start()[1]) for part in slab)
        np.testing.assert_allclose(ys, self.expected(-0.3, 0.0, VISUALS.FLOOR_LAYERS, False), atol=1e-9)
        self.assertEqual(len(VISUALS.construction_layers((0, 0.06, 0, 1), VISUALS.WALL_LAYERS, "left")), 1)

    def test_room_section_and_house_section_carry_layer_lines_in_their_group_but_not_in_the_material(self):
        k = 0.8
        room = VISUALS.room_section(np.array([0.0, 0.0, 0.0]), w=6.2 * k, h=2.5 * k, wall=VISUALS.ROOM_WALL_M * k,
                                    slab=VISUALS.ROOM_FLOOR_M * k, ceiling=VISUALS.ROOM_CEILING_M * k, window_side="both")
        house = VISUALS.house_section(scale=1.1)
        for built in (room, house):
            lines = built["construction"].get_family()
            lines = [m for m in lines if getattr(m, "_construction", False)]
            self.assertGreater(len(lines), 8)
            self.assertIn(built["construction"], built["group"].submobjects)
            self.assertFalse(any(getattr(m, "_construction", False) for m in (built["material"] if "material" in built else built["shell"]).get_family()))

    def test_room_shell_draws_the_layers_into_walls_floor_and_roof(self):
        k = 0.8
        room = VISUALS.room_shell(np.array([0.0, 0.0, 0.0]), 6.2 * k, 2.5 * k, wall=VISUALS.ROOM_WALL_M * k, slab=VISUALS.ROOM_FLOOR_M * k,
                                  ceiling=VISUALS.ROOM_CEILING_M * k, window_side="both", window_y=0.3, window_h=1.4 * k)
        lines = [m for m in room[0].get_family() if getattr(m, "_construction", False)]
        self.assertGreater(len(lines), 8)
        self.assertTrue(all(m.get_stroke_width() == 1.1 for m in lines))
        plain = VISUALS.room_shell(np.array([0.0, 0.0, 0.0]), 0.64, 0.42, wall=0.06, slab=0.06, layered=False)
        self.assertFalse(any(getattr(m, "_construction", False) for m in plain.get_family()))

    def test_roof_and_polygon_wall_lines_follow_their_slopes(self):
        roof = VISUALS.roof_layers([np.array([0.0, 0.0, 0.0]), np.array([2.0, 1.0, 0.0]), np.array([4.0, 0.0, 0.0])],
                                   np.array([0.0, -0.5, 0.0]), VISUALS.ROOF_LAYERS)
        self.assertEqual(len(roof), 3)
        shares = np.cumsum([share for _, share in VISUALS.ROOF_LAYERS])[:-1]
        for line, share in zip(roof, shares):
            points = np.array(line.points)
            np.testing.assert_allclose([points[:, 1].min(), points[:, 1].max()], [-0.5 * (1 - share), 1.0 - 0.5 * (1 - share)], atol=1e-9)
            np.testing.assert_allclose([points[:, 0].min(), points[:, 0].max()], [0.0, 4.0], atol=1e-9)
        wall = VISUALS.wall_polygon_layers(0.5, 0.0, 0.0, 3.0, 3.4, VISUALS.WALL_LAYERS)
        for line in wall:
            self.assertGreaterEqual(float(line.get_end()[1]), 3.0)
            self.assertLessEqual(float(line.get_end()[1]), 3.4)


class LayerTextureTest(unittest.TestCase):
    def test_masonry_joints_follow_the_real_course_height_and_insulation_zigzags_stay_inside(self):
        per_metre, bounds = 3.6, (0.0, 1.3, 0.0, 1.85)
        joints = VISUALS.layer_texture("masonry", bounds, per_metre, VISUALS.P_ORANGE)
        ys = sorted(float(line.get_start()[1]) for line in joints)
        course = VISUALS.LAYER_TEXTURE_COURSE_M["masonry"] * per_metre
        np.testing.assert_allclose(np.diff(ys), course, atol=1e-9)
        self.assertEqual(len(joints), int((bounds[3] - bounds[2]) / course - 1e-6))
        block = VISUALS.layer_texture("block", bounds, per_metre, VISUALS.P_ORANGE)
        self.assertLess(len(block), len(joints))
        fibre = VISUALS.layer_texture("insulation", (1.3, 2.02, 0.0, 1.85), per_metre, VISUALS.P_CYAN)
        points = np.array(fibre[0].points)
        self.assertGreaterEqual(points[:, 0].min(), 1.3)
        self.assertLessEqual(points[:, 0].max(), 2.02)
        self.assertLessEqual(points[:, 1].max(), 1.85 + 1e-9)
        self.assertEqual(len(VISUALS.layer_texture("plaster", bounds, per_metre, VISUALS.P_WHITE)), 0)


class RaffstoreRealDimensionsTest(unittest.TestCase):
    def test_lamellae_head_and_rail_keep_their_real_sizes_at_any_drawing_scale(self):
        case = CASES["raffstore"]
        for metre in (case["metre"], 2.0 * case["metre"]):
            glyph = VISUALS.raffstore_glyph(case["x"], case["y_top"] * metre, case["y_bot"] * metre, metre=metre)
            chords = [np.linalg.norm(inner - outer) for outer, inner in glyph["slats"]]
            np.testing.assert_allclose(chords, case["lamella_m"] * metre)
            np.testing.assert_allclose(np.diff(glyph["ys"]), -case["pitch_m"] * metre, atol=1e-9 * metre)
            self.assertGreaterEqual(len(glyph["slats"]), case["min_lamellae"])
            self.assertAlmostEqual(glyph["head"].width, case["head_m"][0] * metre)
            self.assertAlmostEqual(glyph["head"].height, case["head_m"][1] * metre)
            self.assertAlmostEqual(glyph["rail"].height, case["rail_m"][1] * metre)
            self.assertAlmostEqual(glyph["group"].get_top()[1], case["y_top"] * metre, places=6)
            self.assertAlmostEqual(glyph["group"].get_bottom()[1], case["y_bot"] * metre, places=6)

    def test_blind_without_metre_is_taken_as_one_and_a_half_metres(self):
        glyph = VISUALS.raffstore_glyph(0.0, 1.5, 0.0)
        self.assertAlmostEqual(glyph["metre"], 1.0)


class WindowOuterLeafPaneTest(unittest.TestCase):
    def test_pane_depth_caps_on_thick_walls(self):
        case = CASES["window"]
        thick = VISUALS.window_glyph(case["x"], case["sill"], case["lintel"], depth=case["depth"], wall=case["thickWall"])
        span = abs(thick["sash"][0].get_right()[0] - thick["sash"][0].get_left()[0])
        self.assertLessEqual(span, case["paneCap"] + 1e-9)


if __name__ == "__main__":
    unittest.main()
