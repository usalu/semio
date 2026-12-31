"""🧪 Beat3 Konvektion keeps the air-loop path geometry but hides its cyan stroke."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"


def _beat3_body(text: str) -> str:
    start = text.index(f"class {CASES['beat3LoopGuide']['sceneClass']}")
    end = text.index("class ", start + 1)
    return text[start:end]


class Beat3LoopGuideTest(unittest.TestCase):
    def test_air_loop_stroke_is_hidden(self):
        body = _beat3_body(SOURCE.read_text(encoding="utf-8"))
        self.assertIn("loop_guide = loop.copy().set_stroke", body)
        self.assertIn(CASES["beat3LoopGuide"]["requiredStroke"], body)
        self.assertNotIn(
            f"loop_guide = loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, {CASES['beat3LoopGuide']['forbiddenStroke']})",
            body,
        )
        self.assertIn(CASES["beat3LoopGuide"]["keepsLoopFlow"], body)

    def test_manim_zero_stroke_opacity_matches_case(self):
        from manim import VMobject

        guide = VMobject().set_stroke(opacity=float(CASES["beat3LoopGuide"]["requiredStroke"].split("=")[1]))
        self.assertEqual(guide.get_stroke_opacity(), 0.0)


def _scene_body(text: str, scene: str) -> str:
    start = text.index(f"class {scene}")
    nxt = text.find("\nclass ", start + 1)
    return text[start:] if nxt < 0 else text[start:nxt]


class Beat5LoopGuideTest(unittest.TestCase):
    def test_summary_air_loop_stroke_is_hidden(self):
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), CASES["beat5LoopGuide"]["sceneClass"])
        self.assertIn("loop_guide = loop.copy().set_stroke", body)
        self.assertIn(CASES["beat5LoopGuide"]["requiredStroke"], body)
        self.assertNotIn(
            f"loop_guide = loop.copy().set_stroke(color=PASTEL_CYAN, width=2.0, {CASES['beat5LoopGuide']['forbiddenStroke']})",
            body,
        )



class StageConstructionDetailTest(unittest.TestCase):
    def test_stage_draws_layered_walls_floor_and_roof(self):
        """🧱 Shared fundamentals stage keeps construction layer lines on wall, floor and roof."""
        case = CASES["stageConstructionDetail"]
        body = SOURCE.read_text(encoding="utf-8").split("def _stage")[1].split("\ndef _show_stage")[0]
        for needle in case["required"]:
            self.assertIn(needle, body)


class FacadeWindowTest(unittest.TestCase):
    def test_window_sits_inside_the_facade_with_wall_on_every_side(self):
        """🪟 Language-agnostic: the window rectangle lies strictly inside the facade rectangle, at both facade widths, with wall material above, below, left and right."""
        import importlib.util

        spec = importlib.util.spec_from_file_location("heating_fundamentals_clip", SOURCE)
        clip = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(clip)
        case = CASES["facadeWindow"]
        tol = case["tolerance"]
        window = clip._facade_window(case["windowCenter"], case["unitPerMetre"])
        self.assertAlmostEqual(window["width"], case["windowWidthMetres"] * case["unitPerMetre"], delta=tol)
        self.assertAlmostEqual(window["height"], case["windowHeightMetres"] * case["unitPerMetre"], delta=tol)
        left, right = case["windowCenter"][0] - window["width"] / 2, case["windowCenter"][0] + window["width"] / 2
        bottom, top = case["windowCenter"][1] - window["height"] / 2, case["windowCenter"][1] + window["height"] / 2
        for width in case["facadeWidthMetres"]:
            facade_left = case["facadeLeft"]
            facade_right = facade_left + width * case["unitPerMetre"]
            facade_bottom = case["facadeCenterY"] - case["facadeHeightMetres"] * case["unitPerMetre"] / 2
            facade_top = case["facadeCenterY"] + case["facadeHeightMetres"] * case["unitPerMetre"] / 2
            for margin in (left - facade_left, facade_right - right, bottom - facade_bottom, facade_top - top):
                self.assertGreaterEqual(margin, case["minWallMargin"] - tol)

    def test_module_facade_matches_case(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location("heating_fundamentals_clip", SOURCE)
        clip = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(clip)
        case = CASES["facadeWindow"]
        self.assertEqual((clip.B9_FACADE_LEFT, clip.B9_FACADE_CY), (case["facadeLeft"], case["facadeCenterY"]))
        self.assertEqual(tuple(clip.B9_WIN_C), tuple(case["windowCenter"]))
        self.assertEqual(clip.B9_UNIT_PER_M, case["unitPerMetre"])
        self.assertEqual((clip.B9_W, clip.B9_H), (case["facadeWidthMetres"][0], case["facadeHeightMetres"]))


def _clip():
    """📦 The fundamentals clip module, loaded once."""
    import importlib.util

    if "module" not in _CLIP:
        spec = importlib.util.spec_from_file_location("heating_fundamentals_clip", SOURCE)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        _CLIP["module"] = module
    return _CLIP["module"]


_CLIP: dict = {}


class StageWallTest(unittest.TestCase):
    def test_stage_wall_is_the_1960_wall_at_the_room_metre(self):
        """🧱 The stage wall is 40 cm thick at the room metre and its layer lines split it 1.5 / 36.5 / 2 cm."""
        clip, case = _clip(), CASES["stageWall"]
        thickness = (clip.WALL_X1 - clip.WALL_X0) / clip._ROOM_METRE
        self.assertAlmostEqual(thickness, case["thicknessMetres"], delta=case["thicknessTolerance"])
        shares = [share for _kind, share in clip.STAGE_WALL_LAYERS]
        total = sum(case["layerMetres"])
        for share, metres in zip(shares, case["layerMetres"]):
            self.assertAlmostEqual(share, metres / total, delta=case["shareTolerance"])
        self.assertAlmostEqual(sum(shares), 1.0, delta=case["shareTolerance"])


class WallProfileTest(unittest.TestCase):
    def _network(self, resistances, theta_i, theta_e):
        """🔌 Node temperatures of the series network by Kirchhoff, solved with numpy — independent of the clip's cumulative-sum shortcut."""
        import numpy as np

        n = len(resistances) - 1
        conductance = 1.0 / np.array(resistances)
        matrix, rhs = np.zeros((n, n)), np.zeros(n)
        for k in range(n):
            matrix[k, k] = conductance[k] + conductance[k + 1]
            if k > 0:
                matrix[k, k - 1] = -conductance[k]
            if k < n - 1:
                matrix[k, k + 1] = -conductance[k + 1]
        rhs[0] += conductance[0] * theta_i
        rhs[-1] += conductance[-1] * theta_e
        return [theta_i, *np.linalg.solve(matrix, rhs), theta_e]

    def test_profile_matches_the_resistor_network_and_the_narration(self):
        """🌡️ θ at both wall faces equals the Kirchhoff solution within a rounding step, and the narrated values 16,3 / 1,1 / U 1,43 / 0,16 are those."""
        clip, case = _clip(), CASES["wallProfile"]
        old = tuple((n, x["d"], x["lambda"], c, k) for x, (n, _d, _l, c, k) in zip(case["old"], clip.WALL_1960))
        new = old[:2] + (("Dämmung", case["insulation"]["d"], case["insulation"]["lambda"], clip.INSULATION, "insulation"),) + old[2:]
        for layers, expected in ((old, case["expectedOld"]), (new, case["expectedNew"])):
            exact = [case["rsi"], *[layer[1] / layer[2] for layer in layers], case["rse"]]
            reference = self._network(exact, case["thetaInside"], case["thetaOutside"])
            shown = clip._wall_profile(layers, case["thetaInside"], case["thetaOutside"])
            self.assertEqual(len(shown), len(reference) )
            for got, want in zip(shown, reference):
                self.assertAlmostEqual(got, want, delta=case["tolerance"])
            self.assertAlmostEqual(1.0 / sum(clip._wall_terms(layers)), expected["u"], delta=0.006)
            self.assertAlmostEqual(shown[-2], expected.get("thetaSurfaceOutside", shown[-2]), delta=case["tolerance"] + 0.04)
        profile = clip._wall_profile(old, case["thetaInside"], case["thetaOutside"])
        self.assertAlmostEqual(profile[1], case["expectedOld"]["thetaSurfaceInside"], delta=case["tolerance"])
        self.assertAlmostEqual(sum(clip._wall_terms(new)), case["expectedNew"]["resistance"], delta=1e-9)
        narration = " ".join(text for _key, _en, text in clip.Beat5_Zusammenfassung.NARRATION)
        for number in ("16,3", "1,1"):
            self.assertIn(number, narration)

    def test_most_of_the_drop_sits_in_the_insulation(self):
        """🧊 In the renovated wall the insulation takes more than 85 % of the temperature drop — the brick stays warm."""
        clip = _clip()
        thetas = clip._wall_profile(clip.WALL_SANIERT, 20.0, 0.0)
        insulation_drop = thetas[3] - thetas[4]
        self.assertGreater(insulation_drop / 20.0, 0.85)


class AirLoopTest(unittest.TestCase):
    def test_parcel_temperature_follows_the_loop_and_density_the_gas_law(self):
        """🎈 31 / 24 / 17 °C at the loop's knots; ρ = pM/(RT) agrees with scipy's gas constant and the ISA value, and warm air is lighter."""
        from scipy import constants

        clip, case = _clip(), CASES["airLoop"]
        knots = clip._loop_knots(clip._loop_points())
        self.assertEqual(list(knots), sorted(knots))
        for t, theta in zip(knots, case["thetaKnots"]):
            self.assertAlmostEqual(clip._air_theta(t), theta, delta=1e-9)
        for theta in (31.0, 24.0, 17.0, case["isaTheta"]):
            reference = constants.atm / (constants.R / case["molarMassAir"] * (theta + constants.zero_Celsius))
            self.assertAlmostEqual(clip._air_density(theta), reference, delta=case["densityTolerance"])
        self.assertAlmostEqual(clip._air_density(case["isaTheta"]), case["isaDensity"], delta=case["densityTolerance"])
        self.assertLess(clip._air_density(31.0), clip._air_density(17.0))

    def test_parcel_rides_the_flow_front_then_circles_on_the_clock(self):
        """📍 While the flow is still opening the parcel sits at the front; once the roll is closed it continues from the radiator with the clock."""
        clip = _clip()

        class Value:
            def __init__(self, value):
                self.value = value

            def get_value(self):
                return self.value

        reach, clock = Value(0.4), Value(10.0)
        progress = clip._parcel_progress(reach, clock, 7.0)
        self.assertAlmostEqual(progress(), 0.4)
        reach.value = 1.06
        self.assertAlmostEqual(progress(), 0.0, delta=1e-9)
        clock.value = 10.0 + 3.5
        self.assertAlmostEqual(progress(), 0.5, delta=1e-9)


class PlanckTest(unittest.TestCase):
    def test_peaks_sit_at_wiens_wavelength(self):
        """🌈 The black-body curves peak at b/T (scipy's Wien constant) and the optimizer of scipy agrees with the clip's grid maximum."""
        import numpy as np
        from scipy import constants, optimize

        clip, case = _clip(), CASES["planck"]
        self.assertAlmostEqual(clip.PLANCK_C2_MK, constants.h * constants.c / constants.k, delta=case["secondRadiationConstantTolerance"] * clip.PLANCK_C2_MK)
        grid = np.geomspace(0.1, 200.0, 20000)
        for kelvin in (case["sunK"], case["roomK"]):
            wien = constants.Wien * 1e6 / kelvin
            peak = grid[np.argmax(clip._planck_unit(kelvin, grid))]
            self.assertAlmostEqual(peak / wien, 1.0, delta=case["peakTolerance"])
            found = optimize.minimize_scalar(lambda u: -clip._planck(u, kelvin), bounds=(wien / 2, wien * 2), method="bounded").x
            self.assertAlmostEqual(found / wien, 1.0, delta=case["peakTolerance"])
            self.assertAlmostEqual(float(clip._planck_unit(kelvin, [wien])[0]), 1.0, delta=0.01)

    def test_sun_is_short_wave_and_room_long_wave(self):
        """☀️ Almost none of the room curve lies below 3 µm and almost none of the sun curve above 3 µm."""
        import numpy as np

        clip, case = _clip(), CASES["planck"]
        um = np.geomspace(0.2, 50.0, 4000)
        weights = {k: clip._planck(um, k) for k in (case["sunK"], case["roomK"])}
        for kelvin, short in ((case["sunK"], True), (case["roomK"], False)):
            area = np.trapezoid(weights[kelvin], um)
            below = np.trapezoid(np.where(um < 3.0, weights[kelvin], 0.0), um)
            self.assertGreater(below / area, 0.9) if short else self.assertLess(below / area, 0.001)


class ProfileCardTest(unittest.TestCase):
    def test_card_holds_every_part_inside_its_box_above_the_formula_band(self):
        """📊 Profile, dots, tags, bar and films lie inside the card; the card ends above the formula band; the narrated temperatures are tagged."""
        import numpy as np

        clip, case = _clip(), CASES["profileCard"]
        x0, x1, y0, y1 = case["box"]
        self.assertEqual(tuple(clip.CARD_BOX), tuple(case["box"]))
        self.assertGreater(y0, case["formulaBandTop"])
        card = clip._profile_card({"p": lambda x, y: np.array([x, y, 0.0])})
        for key in ("axes", "bar", "profile", "dots", "tags", "films"):
            part = card[key]
            self.assertGreaterEqual(part.get_left()[0], x0, key)
            self.assertLessEqual(part.get_right()[0], x1, key)
            self.assertGreaterEqual(part.get_bottom()[1], y0, key)
            self.assertLessEqual(part.get_top()[1], y1, key)
        nodes = np.array(card["path"])
        self.assertTrue(np.all(np.diff(nodes[:, 0]) >= 0) and np.all(np.diff(nodes[:, 1]) <= 1e-9))
        self.assertEqual(len(card["tags"]), len(case["narrated"]))


class WallSectionTest(unittest.TestCase):
    def test_columns_are_drawn_at_their_real_thickness_without_lines_in_any_layer(self):
        """🏚️ Each layer column is d × per-metre wide (never below the minimum), edges are increasing; no layer carries a line, insulation carries only small air pockets that lie inside it and never touch."""
        import numpy as np
        from manim import Circle

        clip = _clip()
        for layers in (clip.WALL_1960, clip.WALL_SANIERT):
            section = clip._wall_section(np.zeros(3), layers)
            self.assertEqual(len(section.edges), len(layers) + 3)
            self.assertTrue(all(b > a for a, b in zip(section.edges, section.edges[1:])))
            for col, layer in zip(list(section)[1:-1], layers):
                self.assertAlmostEqual(col.width, max(clip.B8_MIN_W, layer[1] * clip.B8_UNIT_PER_M), delta=0.02)
                pockets = [m for m in col.get_family()[1:] if len(m.points)]
                self.assertEqual(len(pockets) > 0, layer[4] == "insulation", layer[4])
                for pocket in pockets:
                    self.assertIsInstance(pocket, Circle)
                    self.assertGreater(pocket.get_left()[0], col.get_left()[0])
                    self.assertLess(pocket.get_right()[0], col.get_right()[0])
                centres = np.array([p.get_center()[:2] for p in pockets]).reshape(-1, 2)
                radii = np.array([p.width / 2 for p in pockets])
                gaps = np.linalg.norm(centres[:, None] - centres[None], axis=-1) - radii[:, None] - radii[None] + 1e9 * np.eye(len(pockets))
                self.assertTrue(np.all(gaps > 0))
            self.assertAlmostEqual(section.height, clip.B8_WALL_H, delta=1e-6)

    def test_profile_line_stays_between_the_zone_temperatures(self):
        """📉 The profile line keeps within its band and falls monotonically from the warm to the cold side."""
        import numpy as np

        clip = _clip()
        section = clip._wall_section(np.zeros(3), clip.WALL_SANIERT)
        line, dots = clip._wall_profile_line(section, clip.WALL_SANIERT, 0.0)
        ys = line.points[::3, 1]
        self.assertLessEqual(ys.max(), clip.B8_PROFILE_Y[1] + 1e-6)
        self.assertGreaterEqual(ys.min(), clip.B8_PROFILE_Y[0] - 1e-6)
        self.assertTrue(np.all(np.diff(ys) <= 1e-9))
        self.assertEqual(len(dots), 2)


class NoTextureTest(unittest.TestCase):
    def test_clip_never_asks_for_a_material_texture(self):
        """🚫 Correction of the author: walls show layer lines only — the clip calls no texture that draws mortar courses or wool fibre."""
        source = SOURCE.read_text(encoding="utf-8")
        for needle in CASES["noTexture"]["forbidden"]:
            self.assertNotIn(needle, source)


class RadiatorTest(unittest.TestCase):
    def test_radiator_hangs_in_side_view_on_the_partition(self):
        """🔲 The radiator is the narrow side view, touches the partition's room face without entering it, stands on the floor and is the only heater; the occupant and the shelf live behind the partition."""
        clip, case = _clip(), CASES["radiator"]
        stage = clip._stage()
        radiator = stage["radiator"]
        self.assertLess(radiator.width / radiator.height, case["maxWidthToHeight"])
        self.assertAlmostEqual(radiator.get_left()[0], clip.ROOM_X0, delta=case["wallTolerance"])
        self.assertAlmostEqual(radiator.get_bottom()[1], clip.FLOOR_Y, delta=0.02)
        self.assertIn(case["cast"], SOURCE.read_text(encoding="utf-8"))
        self.assertNotIn(case["forbiddenCast"], SOURCE.read_text(encoding="utf-8"))
        for piece in (stage["occupant"], stage["shelf"]):
            self.assertLess(piece.get_right()[0], clip.ROOM_X0 - clip.PARTITION)
            self.assertGreater(piece.get_left()[0], -case["frameHalfWidth"])

    def test_air_loop_and_rays_stay_in_the_free_room(self):
        """🌀 Both streamlines and every inner ray lie between the partition and the exterior wall, above the floor and below the ceiling."""
        import numpy as np

        clip = _clip()
        stage = clip._stage()
        for factor in (1.0, clip.LOOP_INNER):
            path, _color = clip._loop(stage, factor)
            points = np.array([path.point_from_proportion(t) for t in np.linspace(0, 1, 200)])
            self.assertGreaterEqual(points[:, 0].min(), clip.ROOM_X0)
            self.assertLessEqual(points[:, 0].max(), clip.WALL_X0)
            self.assertGreaterEqual(points[:, 1].min(), clip.FLOOR_Y)
            self.assertLessEqual(points[:, 1].max(), clip.CEIL_Y)
        for start, end in clip.INNER_RAYS:
            self.assertGreaterEqual(start[0], clip.RADIATOR[2])
            self.assertLessEqual(end[0], clip.WALL_X0)


class DimensionChainTest(unittest.TestCase):
    def test_labels_keep_their_distance_and_the_drops_add_up(self):
        """📏 Names under the wall never touch, and layer drops plus film drops equal Δθ."""
        import numpy as np

        clip, case = _clip(), CASES["dimensionChain"]
        section = clip._wall_section(np.zeros(3), clip.WALL_SANIERT, case["perMetre"], case["height"])
        thetas = clip._wall_profile(clip.WALL_SANIERT, 20.0, 0.0)
        (line, sizes), names, drops = clip._dimension_chain(section, clip.WALL_SANIERT, -case["height"] / 2, thetas)
        texts = [name[1] for name in names]
        for a, b in zip(texts, texts[1:]):
            self.assertGreater(b.get_left()[0] - a.get_right()[0], case["minGap"])
        self.assertEqual(len(line) - 1, len(clip.WALL_SANIERT) + 1)
        self.assertEqual(len(sizes), len(clip.WALL_SANIERT))
        self.assertAlmostEqual(float(np.sum(-np.diff(thetas))), 20.0, places=9)
        for text in (*sizes, *drops[:-1]):
            self.assertNotIn("{", text.text)

    def test_spread_keeps_the_order_and_the_centre(self):
        """↔️ Labels pushed apart keep their order, their mean and at least the asked gap — checked against numpy."""
        import numpy as np

        clip = _clip()
        spots = np.array(clip._spread([0.0, 0.1, 2.0, 2.05], 0.8))
        self.assertTrue(np.all(np.diff(spots) >= 0.8 - 1e-3))
        self.assertAlmostEqual(float(spots.mean()), float(np.mean([0.0, 0.1, 2.0, 2.05])), places=6)


class FacadeAreaTest(unittest.TestCase):
    def test_wall_area_is_facade_minus_windows_and_gives_the_narrated_watts(self):
        """🧮 13 m × 6 m less two windows of 3 m² is the 72 m² of the calculation; U · A · Δθ gives the 2 060 W and 230 W of the narration."""
        clip, case = _clip(), CASES["facadeArea"]
        self.assertAlmostEqual(clip.B9_WALL_AREA, case["wallAreaM2"])
        self.assertAlmostEqual(clip.B9_W * clip.B9_H - case["windows"] * clip.B9_WIN_W * clip.B9_WIN_H, case["wallAreaM2"])
        for u, watts in ((clip.B9_U_OLD, case["wattsOld"]), (clip.B9_U_NEW, case["wattsNew"])):
            self.assertAlmostEqual(u * clip.B9_WALL_AREA * case["deltaTheta"], watts, delta=case["toleranceW"])


class FacadeCellsTest(unittest.TestCase):
    def test_cells_cover_the_widest_facade_except_the_window(self):
        """🔲 156 − window cells anchors, one per square metre, none behind the window opening, all inside the 26 m facade; rings stay inside their cell."""
        import numpy as np

        clip, case = _clip(), CASES["facadeCells"]
        window = clip._facade_window(clip.B9_WIN_C, clip.B9_UNIT_PER_M)
        left, bottom = clip.B9_FACADE_LEFT, clip.B9_FACADE_CY - clip.B9_H * clip.B9_UNIT_PER_M / 2
        cells = clip._facade_cells(left, bottom, window)
        centres = np.array([[(i + 0.5), (j + 0.5)] for i in range(case["columns"]) for j in range(case["rows"])]) * case["unitPerMetre"] + [left, bottom]
        inside = (np.abs(centres[:, 0] - window["center"][0]) < window["width"] / 2) & (np.abs(centres[:, 1] - window["center"][1]) < window["height"] / 2)
        self.assertEqual(len(cells), case["columns"] * case["rows"] - int(inside.sum()))
        self.assertGreater(int(inside.sum()), 0)
        glyph = clip._flow_glyph(np.zeros(3))
        self.assertLess(glyph[0].width * 2.0 ** 0.5 / 2 + case["minGlyphGap"], case["unitPerMetre"] * 1.0)


class Beat9WallOverlayTest(unittest.TestCase):
    def test_heat_flow_beat_has_no_wall_dots_or_label_plate(self):
        """🧱 Beat 9 wall is the facade only: no red flow-glyph texture, no dark plate behind A/U."""
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), "Beat9_WaermestromFormel")
        case = CASES["beat9WallOverlay"]
        for needle in case["forbidden"]:
            self.assertNotIn(needle, body)
        for needle in case["required"]:
            self.assertIn(needle, body)

    def test_manim_plate_fill_matches_the_forbidden_overlay(self):
        """⬛ The removed plate was a filled Manim rectangle at opacity 0.9, not a stroke."""
        from manim import Rectangle

        case = CASES["beat9WallOverlay"]
        plate = Rectangle(width=1.95, height=0.95, stroke_width=0, fill_opacity=case["plateOpacity"])
        self.assertEqual(plate.stroke_width, 0.0)
        self.assertAlmostEqual(plate.fill_opacity, case["plateOpacity"])
        self.assertGreater(plate.fill_opacity, case["maxAllowedPlateOpacity"])


class SourceChoicesTest(unittest.TestCase):
    def test_insulation_keeps_the_project_colour(self):
        """🎨 Insulation is the yellow of the conduction clip in every R and U beat; masonry stays distinct."""
        clip, case = _clip(), CASES["materialColours"]
        conduction = (SOURCE.parents[1] / "🧱️conduction" / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn(case["conductionNeedle"], conduction)
        self.assertIn(case["fundamentalsNeedle"], SOURCE.read_text(encoding="utf-8"))
        self.assertNotEqual(clip.INSULATION, clip.BRICK)
        self.assertNotEqual(clip.INSULATION, clip.PLASTER)

    def test_beat1_grows_the_temperature_field_with_the_difference(self):
        """🌡️ Beat 1 hides the haze at first and ties it to the driving difference."""
        body = _scene_body(SOURCE.read_text(encoding="utf-8"), "Beat1_DreiWegeDerWaerme")
        for needle in CASES["beat1Haze"]["needles"]:
            self.assertIn(needle, body)


class MorphLeftoverTest(unittest.TestCase):
    def test_readout_splits_into_its_visible_words_and_digits(self):
        """🔢 A readout splits by visible glyphs, so spacer glyphs never shift a digit into the words."""
        clip = _clip()
        for case in CASES["morphLeftovers"]["readouts"]:
            words, digits = clip._split_readout(clip.Text(case["text"]), case["digits"])
            self.assertEqual((len(words), len(digits)), (case["wordGlyphs"], case["digits"]), case["text"])

    def test_no_morphed_word_stays_on_screen(self):
        """👻 Whatever a transition turned into something else is gone when the scene ends."""
        import tempfile
        from unittest import mock

        from manim import tempconfig

        clip = _clip()
        transition = clip._morph.Stage.transition
        for name in CASES["morphLeftovers"]["scenes"]:
            sources = []

            def recorded(stage, transition_id, source=None, target=None):
                sources.extend((transition_id, glyph) for glyph in source.get_family() if len(glyph.points))
                return transition(stage, transition_id, source=source, target=target)

            with self.subTest(scene=name), tempfile.TemporaryDirectory() as media, mock.patch.object(clip._morph.Stage, "transition", recorded), mock.patch.object(clip, "hold_for"), \
                    tempconfig({"dry_run": True, "save_last_frame": True, "quality": "low_quality", "frame_rate": 5, "media_dir": media, "disable_caching": True, "verbosity": "ERROR", "progress_bar": "none"}):
                scene = getattr(clip, name)()
                scene.render()
                shown = {id(member) for mobject in scene.mobjects for member in mobject.get_family()}
                self.assertTrue(sources)
                self.assertEqual([], [transition_id for transition_id, glyph in sources if id(glyph) in shown and max(glyph.get_fill_opacity(), glyph.get_stroke_opacity()) > 0.05])


if __name__ == "__main__":
    unittest.main()
