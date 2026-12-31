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
        self.assertGreater(target.width, window["sash"].width * 3)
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


    def test_windows_span_the_full_wall_thickness_with_sills(self):
        case = CASES["window_full_wall"]
        house = VISUALS.house_section(scale=case["scale"])
        room = VISUALS.room_section([0.0, 0.0, 0.0], w=4.0, h=2.5, wall=case["room_wall"], window=(0.3, 0.85))
        for window in [*house["windows"], *room["windows"]]:
            xs = [v[0] for v in window["sash"][0].get_vertices()]
            self.assertAlmostEqual(max(xs) - min(xs), window["wall"], delta=case["tolerance"])
            self.assertAlmostEqual(min(xs), window["outer"], delta=case["tolerance"])
            outer_sill, inner_sill = window["sills"][1], window["sills"][0]
            self.assertLess(outer_sill.get_left()[0] * window["inward"], window["outer"] * window["inward"])
            self.assertGreater(inner_sill.get_right()[0] * window["inward"], (window["outer"] + window["inward"] * window["wall"]) * window["inward"])

    def test_envelope_hugs_the_house_silhouette_at_the_requested_offset(self):
        case = CASES["envelope"]
        for scale in case["scales"]:
            house = VISUALS.house_section(scale=scale)
            outline = [np.array(p)[:2] for p in house["outer"]]
            edges = list(zip(outline, outline[1:]))

            def distance(point):
                best = np.inf
                for a, b in edges:
                    d = b - a
                    u = float(np.clip(np.dot(point - a, d) / np.dot(d, d), 0.0, 1.0))
                    best = min(best, float(np.linalg.norm(point - (a + u * d))))
                return best

            for off in case["offsets"]:
                points = VISUALS.envelope_points(house, off)
                for index in case["checked"]:
                    self.assertAlmostEqual(distance(points[index][:2]), off, delta=case["tolerance"] * scale)
                closed = VISUALS.envelope_points(house, off, floor=True)
                self.assertLess(closed[0][1], house["floor"].get_bottom()[1])
                self.assertAlmostEqual(points[0][0], house["bottom_left"][0] - off)
                self.assertAlmostEqual(points[-1][0], house["bottom_right"][0] + off)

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
                if len(getattr(part, "points", [])) and part not in window["reveal"].get_family() and part not in window["sills"].get_family():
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


class WindowBlindTest(unittest.TestCase):
    """🪟 The blind hangs on the outer face at the house metre: real lamellae, head box on the lintel, within the opening."""

    def _blinds(self, storey):
        case = CASES["windowBlind"]
        scale = storey / 1.2
        house = VISUALS.detail_house_windows(VISUALS.house_section(np.array([0.0, case["centerY"], 0.0]), scale=scale))
        metre = VISUALS.room_metre(house["storey_height"])
        return house, metre, [VISUALS.window_blind(window, metre) for window in house["windows"]]

    def test_lamella_pitch_and_chord_keep_their_real_size_at_every_house_scale(self):
        case = CASES["windowBlind"]
        for storey in case["storeys"]:
            _, metre, blinds = self._blinds(storey)
            for blind in blinds:
                chords = [np.linalg.norm(inner - outer) for outer, inner in blind["slats"]]
                np.testing.assert_allclose(chords, case["lamella_m"] * metre)
                np.testing.assert_allclose(np.diff(blind["ys"]), -case["pitch_m"] * metre, atol=1e-9)
                self.assertAlmostEqual(blind["metre"], metre)
                self.assertGreaterEqual(len(blind["slats"]), case["minLamellae"])

    def test_blind_spans_the_opening_plus_head_box_and_never_exceeds_it_by_more_than_the_rail_drop(self):
        from scipy.spatial import ConvexHull

        case = CASES["windowBlind"]
        for storey in case["storeys"]:
            _, metre, blinds = self._blinds(storey)
            for window, blind in zip(self._blinds(storey)[0]["windows"], blinds):
                points = np.vstack([np.asarray(part.points)[:, :2] for part in blind["group"].family_members_with_points()])
                hull = points[ConvexHull(points).vertices]
                self.assertAlmostEqual(hull[:, 1].max(), window["lintel"] + case["head_m"][1] * metre, places=6)
                self.assertAlmostEqual(hull[:, 1].min(), window["sill"] - case["rail_drop_m"] * metre, places=6)
                self.assertGreater(hull[:, 1].min(), window["sill"] - 2 * case["rail_drop_m"] * metre)

    def test_blind_hangs_in_front_of_the_outer_face_and_clears_the_drip_sill(self):
        case = CASES["windowBlind"]
        for storey in case["storeys"]:
            house, metre, blinds = self._blinds(storey)
            for window, blind in zip(house["windows"], blinds):
                reach = blind["group"].get_right()[0]
                drip = window["sills"][1].get_left()[0]
                self.assertLess(reach, drip - case["standoff_m"] * metre + 1e-9)
                self.assertLess(reach, window["outer"])
                self.assertAlmostEqual(blind["head"].get_right()[0], drip - case["standoff_m"] * metre, places=6)

    def test_blind_height_is_the_window_not_a_stretch_of_a_fixed_blind(self):
        case = CASES["windowBlind"]
        for storey in case["storeys"]:
            house, metre, blinds = self._blinds(storey)
            for window, blind in zip(house["windows"], blinds):
                height = (window["lintel"] - window["sill"]) / metre
                self.assertAlmostEqual(blind["group"].height / metre, height + case["head_m"][1] + case["rail_drop_m"], places=6)
                self.assertNotAlmostEqual(blind["metre"], blind["group"].height / 1.5, places=3)


class WindowOuterLeafPaneTest(unittest.TestCase):
    def test_pane_depth_fills_thick_walls(self):
        case = CASES["window"]
        thick = VISUALS.window_glyph(case["x"], case["sill"], case["lintel"], depth=case["depth"], wall=case["thickWall"])
        span = abs(thick["sash"][0].get_right()[0] - thick["sash"][0].get_left()[0])
        self.assertAlmostEqual(span, case["thickWall"], places=9)


class FurnishingTest(unittest.TestCase):
    """🛋️ Rooms are furnished at true metres: outline metre and floor, bounds-placed furniture, house occupants."""

    def test_outline_metre_splits_the_outline_into_clear_height_and_slabs(self):
        case = CASES["furnishing"]
        for height in case["heights"]:
            metre = VISUALS.outline_metre(height)
            np.testing.assert_allclose(metre * (case["clearM"] + case["floorM"] + case["ceilingM"]), height)
            self.assertAlmostEqual(VISUALS.outline_floor_y(case["centerY"], height), case["centerY"] - height / 2 + case["floorM"] * metre)

    def test_furnish_puts_the_drawn_left_or_right_edge_on_the_requested_x(self):
        case = CASES["furnishing"]["furnish"]
        for side in ("left", "right"):
            for edge in case["edges"]:
                with self.subTest(side=side, edge=edge):
                    piece = VISUALS.furnish(case["cast"], case["metre"], case["floorY"], **{side: edge})
                    points = np.array([point[:2] for part in piece.family_members_with_points() for point in part.points])
                    self.assertAlmostEqual(points[:, 0].min() if side == "left" else points[:, 0].max(), edge, delta=case["tolerance"])
                    self.assertAlmostEqual(points[:, 1].max() - case["floorY"], case["heightM"] * case["metre"], delta=case["tolerance"])
                    self.assertAlmostEqual(np.ptp(points[:, 0]), case["widthM"] * case["metre"], delta=case["tolerance"])

    def test_furnished_house_seats_two_people_inside_their_storeys(self):
        case = CASES["furnishing"]["house"]
        house = VISUALS.house_section(np.array(case["center"]), scale=case["scale"])
        furnished = VISUALS.furnish_house(house)
        metre = VISUALS.room_metre(house["storey_height"])
        floors = (house["y_f"], float(house["level_1"].get_top()[1]))
        self.assertEqual(len(furnished["pieces"]), 2)
        for (x0, x1, top), floor in zip(furnished["boxes"], floors):
            self.assertGreaterEqual(x0, house["x_l"])
            self.assertLessEqual(x1, house["x_r"])
            self.assertTrue(case["seatedTopM"][0] <= (top - floor) / metre <= case["seatedTopM"][1])


if __name__ == "__main__":
    unittest.main()
