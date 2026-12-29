"""🧪 Portable heating architecture cases: hidden air-path guides and one heat-flow symbol Q̇."""

import importlib
import json
import re
import sys
import unittest
from pathlib import Path

import numpy as np

CHAPTERS = Path(__file__).resolve().parent.parent
ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CLIP = "🎓️teaching.🏛️architecture.⚡️energy.🔥️heating.🎬️clip."


def clip(chapter):
    """🎬 Authored clip module of one heating chapter."""
    return importlib.import_module(f"{CLIP}{chapter}.🐍️")


def drawn_bounds(piece):
    """📐 Drawn ``(x0, x1, y0, y1)`` of a mobject over all its points."""
    points = np.array([[p[0], p[1]] for member in piece.family_members_with_points() for p in member.points])
    return points[:, 0].min(), points[:, 0].max(), points[:, 1].min(), points[:, 1].max()


def catalog_dimensions(asset):
    """📖 Catalog ``heightM`` and ``widthM`` of an asset — the oracle independent of the drawn cast."""
    folder = next(CHAPTERS.parents[2].glob(f"🧍️staffage/🗂️catalog/*/{asset}"))
    return json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]["dimensions"]


def cast_asset(cast):
    """🗂️ Catalog asset a staffage cast draws."""
    manifest = json.loads((CHAPTERS.parents[1] / "🏗️authoring" / "🎨️visuals" / "🧍️staffage" / "🔣️.json").read_text(encoding="utf-8"))
    return manifest["casts"][cast]["asset"]


def source(chapter):
    """📖 Authored scene source of one heating chapter."""
    return (CHAPTERS / chapter / "🐍️.py").read_text(encoding="utf-8")


class HeatingArchitecture(unittest.TestCase):
    """🏛️ Air movement stays particles only; the heat flow is Q̇ in heating and ventilation."""

    def test_air_path_guides_stay_hidden(self):
        for case in CASES["air_guides_hidden"]:
            with self.subTest(chapter=case["chapter"], call=case["call"]):
                self.assertIn(case["call"], source(case["chapter"]))

    def test_heat_flow_is_written_q_dot(self):
        case = CASES["heat_flow_symbol"]
        for chapter in case["chapters"]:
            text = source(chapter)
            for token in case["forbidden"]:
                with self.subTest(chapter=chapter, token=token):
                    self.assertNotIn(token, text)
        for chapter, token in case["required"].items():
            with self.subTest(chapter=chapter, token=token):
                self.assertIn(token, source(chapter))

    def test_equilibrium_label_appears_after_readouts_fade(self):
        case = CASES["equilibrium_label_handoff"]
        conduction = next(CHAPTERS.glob("*conduction*/🐍️.py")).read_text(encoding="utf-8")
        transitions = json.loads(next(CHAPTERS.glob("*conduction*/🔀️transitions/🔣️.json")).read_text(encoding="utf-8"))
        item = next(t for t in transitions["transitions"] if t["id"] == case["transition_id"])
        self.assertEqual(item["recipe"], case["recipe"])
        self.assertIs(item["source"], None)
        self.assertLess(conduction.index(case["fade_out_marker"]), conduction.index(case["appear_marker"]))



    def test_micro_lattice_motion_stays_continuous(self):
        from manim import ValueTracker

        case = CASES["micro_lattice_motion"]
        visuals = (CHAPTERS.parents[1] / "🏗️authoring" / "🎨️visuals" / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn(case["hold_for_wait"], visuals)
        conduction = next(CHAPTERS.glob("*conduction*/🐍️.py")).read_text(encoding="utf-8")
        self.assertIn(case["heat_attr"], conduction)
        self.assertIn(case["updater_dt"], conduction)
        for token in case["forbidden"]:
            self.assertNotIn(token, conduction)
        clock = ValueTracker(0.0)
        lattice = clip("🧱️conduction")._lattice(np.array(case["xs"]), case["ys"], clock, cuts=case["cuts"])
        lattice["state"]["heat"] = lambda x: np.full_like(x, case["heat"])
        atoms = [dot for group in lattice["atoms"] for dot in group]
        previous = None
        for frame in range(int(case["fps"] * case["seconds"])):
            clock.set_value(frame / case["fps"])
            lattice["driver"].update(0)
            drawn = np.array([dot.get_center()[:2] for dot in atoms])
            if previous is not None:
                self.assertLess(np.linalg.norm(drawn - previous, axis=1).max(), case["maxStepPerFrame"])
            previous = drawn

    def test_r_formula_clears_insulation_slab(self):
        case = CASES["r_formula_clearance"]
        conduction = next(CHAPTERS.glob("*conduction*/🐍️.py")).read_text(encoding="utf-8")
        self.assertIn(case["marker"], conduction)


class HeatingStaffage(unittest.TestCase):
    """🛋️ Heating rooms and houses are inhabited at true catalog size, inside their walls and clear of the flow paths."""

    def test_internal_gains_furniture_stands_at_catalog_size_inside_its_room(self):
        internal = clip("👥️internal-gains")
        tolerance = CASES["staffage"]["tolerance"]
        office = internal._office()
        room = office["room"]
        metre = room["h"] / VISUALS.ROOM_CLEAR_M[1]
        pieces = {"shelf": office["shelf"], "worker": office["worker"]["group"], "server": internal._server(office, 0.0),
                  "lamp": internal._pendant(office, "shared-lamp-off-winter")}
        for case in CASES["staffage"]["internalOffice"]["pieces"]:
            with self.subTest(piece=case["piece"]):
                dims = catalog_dimensions(cast_asset(case["cast"]))
                x0, x1, y0, y1 = drawn_bounds(pieces[case["piece"]])
                self.assertAlmostEqual(y1 - y0, dims["heightM"] * metre, delta=tolerance)
                self.assertAlmostEqual(x1 - x0, dims["widthM"] * metre, delta=tolerance)
                self.assertGreaterEqual(x0, room["x_l"] - tolerance)
                self.assertLessEqual(x1, room["x_r"] + tolerance)
                self.assertLessEqual(y1, room["y_c"] + tolerance)
                if case["standsOnFloor"]:
                    self.assertAlmostEqual(y0, room["y_f"], delta=tolerance)
        self.assertAlmostEqual(drawn_bounds(office["shelf"])[1], room["x_r"], delta=tolerance)

    def test_internal_gains_figures_use_the_real_room_metre(self):
        text = source("👥️internal-gains")
        for needle in CASES["staffage"]["internalMetre"]["required"]:
            self.assertIn(needle, text)
        for needle in CASES["staffage"]["internalMetre"]["forbidden"]:
            self.assertNotIn(needle, text)

    def test_shade_blind_uses_the_room_metre_and_the_bookshelf_clears_the_sunlit_floor(self):
        case = CASES["staffage"]["solarShade"]
        body = source("☀️solar-gains").split("class Beat5_Verschattung")[1]
        self.assertIn(case["raffstore"], body)
        self.assertIn(f"slab_left, room_end_x = glass_out, {case['roomEndX']}", body)
        metre = VISUALS.room_metre(case["ceilingY"] - case["floorY"])
        glyph = VISUALS.raffstore_glyph(case["glassOut"] - 0.22, case["wallTop"] + 0.04, case["wallBottom"] - 0.02, metre=metre)
        self.assertAlmostEqual(glyph["metre"], metre)
        self.assertAlmostEqual(glyph["head"].height, VISUALS.RAFFSTORE_HEAD_M[1] * metre)
        dims = catalog_dimensions(cast_asset(case["shelfCast"]))
        shelf_left = case["roomEndX"] - case["shelfInsetU"] - dims["widthM"] * metre
        glass_in = case["glassOut"] + case["facadeThickness"]
        direction = np.array(case["rayDirection"])
        top = np.array([glass_in, case["wallTop"] + case["topRayAboveWallTop"]])
        floor_hit = top + direction * ((case["floorY"] - top[1]) / direction[1])
        self.assertGreater(shelf_left, floor_hit[0])

    def test_seasonal_section_cuts_real_wall_and_slab_thicknesses(self):
        case = CASES["staffage"]["solarSeason"]
        solar = clip("☀️solar-gains")
        geo = solar._room_geo(case["x_w"], case["y_f"], case["s"])
        np.testing.assert_allclose([geo["wall"], geo["slab"]], [case["wallM"] * case["s"], case["slabM"] * case["s"]])
        self.assertAlmostEqual(VISUALS.ROOM_WALL_M, case["wallM"])
        self.assertAlmostEqual(VISUALS.ROOM_FLOOR_M, case["slabM"])
        room = solar._section_room(geo, roof_tip=geo["x_w"] + 1.0)
        self.assertEqual(len(room["layers"]), 5)
        x0, x1, y0, y1 = drawn_bounds(room["shell"])
        self.assertAlmostEqual(x1 - x0, geo["x_w"] - geo["x_b"] + geo["wall"] + 1.0, delta=0.02)

    def test_calculation_gain_rooms_have_real_thicknesses_and_the_label_stays_in_the_frame(self):
        case = CASES["staffage"]["calcGains"]
        calculation = clip("🧮️calculation")
        room = calculation._gain_room(np.array([case["roomX"], 0.0, 0.0]))
        metre = VISUALS.room_metre(case["h"])
        np.testing.assert_allclose([room["w"], room["h"], room["wall"], room["slab"]], [case["w"], case["h"], case["wallM"] * metre, case["slabM"] * metre])
        body = source("🧮️calculation")
        self.assertIn(f"FX, ROOM_X, SOL_Y, INT_Y = {case['fx']}, {case['roomX']}, {case['solY']}, {case['intY']}", body)
        self.assertIn("subtitle.next_to(title, DOWN, buff=0.15).align_to(title, LEFT)", body)

    def test_calculation_loss_house_is_furnished_inside_its_storeys(self):
        case = CASES["staffage"]["calcLosses"]
        text = source("🧮️calculation")
        self.assertIn(case["houseCall"], text)
        self.assertIn(case["occupants"], text)
        house = clip("🧮️calculation")._house(np.array([*case["houseCenter"], 0.0]), scale=case["houseScale"])
        furnished = VISUALS.furnish_house(house)
        for x0, x1, _top in furnished["boxes"]:
            self.assertGreaterEqual(x0, house["x_l"])
            self.assertLessEqual(x1, house["x_r"])

    def test_fundamentals_stage_shelf_stands_in_the_next_room_against_the_partition(self):
        """📚 The radiator hangs in side view on the partition, so the shelf stands behind that partition, inside the frame and clear of every flow path."""
        case = CASES["staffage"]["fundamentals"]
        fundamentals = clip("🧲️fundamentals")
        stage = fundamentals._stage()
        x0, x1, y0, y1 = drawn_bounds(stage["shelf"])
        dims = catalog_dimensions(cast_asset(case["casts"]["shelf"]))
        metre = VISUALS.room_metre(fundamentals.CEIL_Y - fundamentals.FLOOR_Y)
        self.assertAlmostEqual(y1 - y0, dims["heightM"] * metre, delta=0.02)
        self.assertAlmostEqual(y0, fundamentals.FLOOR_Y, delta=0.02)
        self.assertLess(y1, fundamentals.CEIL_Y)
        self.assertGreater(x0, -7.11)
        self.assertLessEqual(x1, fundamentals.ROOM_X0 - fundamentals.PARTITION)
        self.assertLess(fundamentals.ROOM_X0, fundamentals.RADIATOR[2])
        self.assertLess(fundamentals.RADIATOR[2], min(start[0] for start, _end in fundamentals.INNER_RAYS))

    def test_fundamentals_summary_tags_clear_the_ceiling_and_the_standard_fits_beside_the_heading(self):
        case = CASES["staffage"]["fundamentals"]
        fundamentals = clip("🧲️fundamentals")
        self.assertGreaterEqual(fundamentals.ZONE_TAG_Y - (fundamentals.CEIL_Y + fundamentals.ROOF), case["zoneTagClearance"])
        self.assertEqual(fundamentals.DIN_REF_MAX_WIDTH, case["dinRefMaxWidth"])
        ref = fundamentals._din_ref(fundamentals._references.cite(("din-en-iso-6946", "rse")))
        self.assertLessEqual(ref.width, case["dinRefMaxWidth"] + 1e-6)
        self.assertGreaterEqual(ref.get_left()[0], case["refMinLeftX"])


class ContentOf2027(unittest.TestCase):
    """⚖️ The decided content of 29 December 2026 holds in every heating chapter."""

    case = CASES["content_2027"]

    def clause(self, chapter, scene, key):
        """🗣️ English and German text of one narration clause."""
        return dict(zip(("en", "de"), next(row[1:] for row in getattr(clip(chapter), scene).NARRATION if row[0] == key)))

    def test_no_outdated_wording_is_left(self):
        for chapter in self.case["chapters"]:
            for pattern in self.case["forbiddenPatterns"]:
                with self.subTest(chapter=chapter, pattern=pattern):
                    self.assertIsNone(re.search(pattern, source(chapter)))

    def test_sensible_heat_is_named_once_in_german(self):
        spoken = []
        for chapter in self.case["chapters"]:
            module = clip(chapter)
            spoken += [row[2] for value in vars(module).values() if isinstance(value, type) and value.__module__ == module.__name__ for row in getattr(value, "NARRATION", [])]
        self.assertEqual(len(re.findall(self.case["sensibleGerman"]["pattern"], " ".join(spoken))), self.case["sensibleGerman"]["count"])

    def test_heat_of_a_person_is_named_with_its_activity(self):
        for row in self.case["spokenWatts"]:
            for language, text in self.clause(row["chapter"], row["scene"], row["clause"]).items():
                with self.subTest(clause=row["clause"], language=language):
                    self.assertIn(row["watts"], text)
                    self.assertIn(row["activity"][language], text)

    def test_facade_irradiance_names_its_orientation(self):
        row = self.case["facade"]
        for language, text in self.clause(row["chapter"], row["scene"], row["clause"]).items():
            self.assertIn(row["names"][language], text)

    def test_one_boiler_and_one_final_energy_in_voice_and_picture(self):
        row, calculation = self.case["boiler"], clip("🧮️calculation")
        self.assertEqual(calculation._ETA_G, row["efficiency"])
        self.assertEqual(round(1.0 / calculation._ETA_G, 2), row["expenditureFactor"])
        shown = f"{round(calculation._Q_E, -2):,.0f}".replace(",", r"\,")
        for text in self.clause("🧮️calculation", row["scene"], row["clause"]).values():
            self.assertIn(shown, text)

    def test_changed_captions_keep_two_lines(self):
        for row in self.case["twoLineCaptions"]:
            for key in row["clauses"]:
                for language, text in self.clause(row["chapter"], row["scene"], key).items():
                    with self.subTest(scene=row["scene"], clause=key, language=language):
                        self.assertGreater(VISUALS.caption_bar(text).width, 0)


if __name__ == "__main__":
    unittest.main()
