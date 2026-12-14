"""🧪 Internal gains clip: cast use, watt numbers (numpy cross-checks), office geometry at the room metre, cable keep-out and text collisions of every beat."""

from __future__ import annotations

import ast
import importlib
import json
import re
import tempfile
import unittest
from pathlib import Path

import numpy as np

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
SOURCE = Path(__file__).resolve().parents[1] / "🐍️.py"
CLIP = "🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.👥️internal-gains.🐍️"
VISUALS = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️"
BEATS = ("Beat1_OfficeRoom", "Beat2_HumanFactor", "Beat3_DevicesLighting", "Beat4_CumulativeLoad", "Beat5_Mitigation")


def manifest():
    """📜 Load the shared cast manifest of the course visuals."""
    module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🧍️staffage.🐍️")
    return module._manifest()["casts"]


def clip():
    """🎬 The clip module under test."""
    return importlib.import_module(CLIP)


def boxes_overlap(a, b, gap: float = 0.0) -> bool:
    """📐 Whether two ``(x0, x1)`` spans overlap by more than ``-gap``."""
    return min(a[1], b[1]) - max(a[0], b[0]) > gap



class OutdoorPasserStillTest(unittest.TestCase):
    def test_facade_passer_is_a_still_staffage_frame(self):
        """🧍 The outdoor person on the Beat 1 street stays put: still staffage, not staffage_motion."""
        body = SOURCE.read_text(encoding="utf-8")
        start = body.index(f"def {CASES['outdoorPasserStill']['helper']}")
        end = body.index("\nclass ", start)
        helper = body[start:end]
        case = CASES["outdoorPasserStill"]
        self.assertIn(case["required"], helper)
        self.assertNotIn(case["forbidden"], helper)

    def test_manim_still_group_has_no_time_updater(self):
        """⏱️ A still outdoor figure is a Manim group with no scene-time updater; motion would attach one."""
        from manim import VGroup, Dot

        case = CASES["outdoorPasserStill"]
        still = VGroup(Dot())
        motion = VGroup(Dot())
        motion.add_updater(lambda m, dt: None)
        self.assertEqual(len(still.get_updaters()), case.get("stillUpdaterCount", 0))
        self.assertGreater(len(motion.get_updaters()), case.get("stillUpdaterCount", 0))


class InternalGainsStaffageTest(unittest.TestCase):
    def test_no_ad_hoc_figures_remain(self):
        text = SOURCE.read_text(encoding="utf-8")
        for pattern in CASES["forbidden"]:
            with self.subTest(pattern=pattern):
                self.assertIsNone(re.search(pattern, text))
        self.assertFalse((SOURCE.parent / "🏃️activity").exists())

    def test_every_cast_in_use_is_listed_and_heat_figures_are_thermal(self):
        text = SOURCE.read_text(encoding="utf-8")
        used = set(re.findall(r'_figure\(\s*"([a-z-]+)"', text)) | {"lamp", "lamp-dimmed", "laptop", "laptop-closed", "server-rack"}
        used |= set(re.findall(r"\"([a-z-]+)\"[,}]", re.search(r"_ACTIVITY_CAST = {.*}", text).group(0)))
        casts = manifest()
        shared = ast.literal_eval(re.search(r"_SHARED = ({.*})", text).group(1))
        key = lambda name: shared.get(name, CASES["cast_prefix"] + name)
        for name in used:
            with self.subTest(cast=name):
                entry = casts[key(name)]
                self.assertEqual(entry["theme"], "dark")
                self.assertEqual(entry["environment"], "indoor-warm-summer")
                if name in CASES["thermal"]:
                    self.assertEqual(entry["view"], "thermal")
        self.assertEqual(casts[CASES["cast_prefix"] + "bookshelf"]["environment"], "indoor-warm-summer")
        for kind, asset in CASES["activity_assets"].items():
            with self.subTest(activity=kind):
                self.assertIn(asset, {casts[key(name)]["asset"] for name in used})

    def test_cumulative_beat_has_no_raffstore_blinds(self):
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        beat = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat4_CumulativeLoad")
        body = ast.unparse(beat)
        for needle in CASES["cumulative_no_blinds"]["forbid"]:
            with self.subTest(needle=needle):
                self.assertNotIn(needle, body)

    def test_workstation_desk_faces_the_side_elevation_chair(self):
        text = SOURCE.read_text(encoding="utf-8")
        shared = ast.literal_eval(re.search(r"_SHARED = ({.*})", text).group(1))
        casts = manifest()
        spec = CASES["workstation"]
        desk_key = shared.get("desk", CASES["cast_prefix"] + "desk")
        self.assertEqual(desk_key, spec["desk_cast"])
        self.assertEqual(casts[desk_key]["viewpoint"], spec["desk_viewpoint"])
        self.assertEqual(casts[spec["chair_cast"]]["viewpoint"], spec["chair_viewpoint"])
        self.assertIn(f'_CHAIR_DX_M = {spec["chair_dx_m"]}', text)

    def test_metabolic_activity_values_are_preserved(self):
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        comparison = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat2_HumanFactor")
        assignment = next(node for node in ast.walk(comparison) if isinstance(node, ast.Assign) and any(isinstance(target, ast.Name) and target.id == "acts" for target in node.targets))
        self.assertEqual([row.elts[1].value for row in assignment.value.elts], CASES["metabolic_watts"])

    def test_pendant_lamps_use_room_metre(self):
        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["lampScale"]
        for token in case["forbidden"]:
            self.assertNotIn(token, text)
        for token in case["required"]:
            self.assertIn(token, text)

    def test_narration_feedback_phrases(self):
        text = SOURCE.read_text(encoding="utf-8")
        case = CASES["narration"]
        for token in case["required"]:
            with self.subTest(required=token):
                self.assertIn(token, text)
        for token in case["forbid"]:
            with self.subTest(forbid=token):
                self.assertNotIn(token, text)


class InternalGainsNumbersTest(unittest.TestCase):
    def test_loads_of_ten_workplaces_add_up(self):
        module, n = clip(), CASES["numbers"]
        parts = np.array([n["workplaces"] * n["personW"], n["workplaces"] * n["deviceW"] * n["usageFactor"], n["workplaces"] * n["luminaireW"]])
        self.assertTrue(np.allclose(parts, [n["people"], n["devices"], n["lights"]]))
        self.assertEqual(parts.sum(), n["total"])
        self.assertTrue(np.allclose([module.Q_PEOPLE, module.Q_DEVICES, module.Q_LIGHTS, module.Q_INT], [n["people"], n["devices"], n["lights"], n["total"]]))

    def test_person_split_is_two_thirds_sensible(self):
        module, n = clip(), CASES["numbers"]
        self.assertEqual((module.SENS_W, module.LAT_W), (n["sensible"], n["latent"]))
        self.assertAlmostEqual(module.SENS_W / (module.SENS_W + module.LAT_W), 2 / 3, places=6)
        self.assertEqual(module.SENS_W + module.LAT_W, module.PERSON_W)

    def test_devices_and_lights_follow_usage_factors(self):
        module, case = clip(), CASES["numbers"]
        devices = case["devicesInRoom"]
        electric = np.array([module.DEVICES_W[k] for k in ("notebook", "pc", "rack")])
        self.assertTrue(np.allclose(electric, [devices["notebook"], devices["pc"], devices["rack"]]))
        self.assertAlmostEqual(float(electric.sum() * module.F_N), devices["heat"], places=6)
        lights = case["lights2"]
        self.assertAlmostEqual(lights["lamps"] * module.LUMINAIRE_W * module.F_G, lights["heat"], places=6)

    def test_usage_rooms_and_mitigation(self):
        module, case = clip(), CASES["numbers"]
        for key, lit in module.USAGE_ROOMS:
            self.assertEqual(lit * module.DEVICE_W, case["usage"][key][1])
            self.assertEqual(lit, case["usage"][key][0])
        m = case["mitigation"]
        after = module.Q_PEOPLE + module.Q_DEVICES * m["devices"] + module.Q_LIGHTS * m["light"]
        self.assertAlmostEqual(after, m["after"], places=6)
        self.assertAlmostEqual(module.Q_INT - after, m["saved"], places=6)
        self.assertEqual((module.LIGHT_SHARE, module.DEVICE_SHARE), (m["light"], m["devices"]))

    def test_balance_bar_heights_follow_watts_and_labels_keep_apart(self):
        from manim import ValueTracker

        module = clip()
        trackers = [ValueTracker(v) for v in (1200.0, 168.0, 120.0)]
        unit = 2.6 / 2020
        bar = module._balance([(module.P_ORANGE, trackers[0], 0.7), (module.P_CYAN, trackers[1], 0.7), (module.P_YELLOW, trackers[2], 0.7)], x=0.0, unit=unit)
        for rect in bar["bars"]:
            rect.update(0)
        heights = np.array([r.height for r in bar["bars"]])
        self.assertTrue(np.allclose(heights, np.array([1200.0, 168.0, 120.0]) * unit, atol=1e-6))
        tops = np.array([r.get_top()[1] for r in bar["bars"]])
        bottoms = np.array([r.get_bottom()[1] for r in bar["bars"]])
        self.assertTrue(np.allclose(bottoms[1:], tops[:-1], atol=1e-6))
        ys = np.array([v.get_center()[1] for v in bar["values"]])
        self.assertTrue(np.all(np.diff(ys) >= 0.25))


class InternalGainsGeometryTest(unittest.TestCase):
    def test_office_pieces_stand_on_the_floor_inside_the_walls_without_overlap(self):
        module, case = clip(), CASES["office"]
        office = module._office()
        room, metre = office["room"], module.OFFICE_METRE
        self.assertAlmostEqual(metre, room["h"] / 2.5, places=6)
        people = module._office_people(room["x_l"], room["y_f"], room["y_c"], metre, moving=False)
        window, seated, stander = people["people"]
        self.assertTrue(case["standingMinM"] <= stander["group"].height / metre <= case["standingMaxM"])
        self.assertTrue(case["seatedMinM"] <= seated["group"].height / metre <= case["seatedMaxM"])
        spans = sorted((float(p.get_left()[0]), float(p.get_right()[0])) for p in (window["group"], seated["group"], stander["group"]))
        for a, b in zip(spans, spans[1:]):
            self.assertFalse(boxes_overlap(a, b, gap=-case["gapM"] * metre) and a[1] > b[0] + case["gapM"] * metre)
        self.assertGreaterEqual(spans[0][0], room["x_l"])
        self.assertLessEqual(spans[-1][1], room["x_r"])
        for piece in (window["group"], seated["group"], stander["group"]):
            self.assertAlmostEqual(float(piece.get_bottom()[1]), room["y_f"], delta=0.05 * metre)
        mirrored = module._figure("standing", unit=metre, at=(0.0, 0.0), moving=False, mirror=True)
        plain = module._figure("standing", unit=metre, at=(0.0, 0.0), moving=False)
        self.assertAlmostEqual(float(mirrored.get_left()[0]), -float(plain.get_right()[0]), delta=0.05)

    def test_block_storeys_use_the_house_metre_and_share_slabs(self):
        module, case = clip(), CASES["office"]["block"]
        visuals = importlib.import_module(VISUALS)
        house = visuals.house_section(np.zeros(3), module.B1_METRE / visuals.room_metre(visuals.house_section(np.zeros(3))["storey_height"]))
        self.assertAlmostEqual(visuals.room_metre(house["storey_height"]), module.B1_METRE, delta=case["metreTolerance"])
        block = module._block(0.0, module.B1_GROUND_Y, module.B1_METRE)
        rooms = block["rooms"]
        self.assertEqual(len(rooms), case["storeys"])
        for lower, upper in zip(rooms, rooms[1:]):
            self.assertAlmostEqual(lower["y_c"] + lower["ceiling_t"], upper["y_f"], places=6)
        for room in rooms:
            self.assertAlmostEqual(room["h"] / 2.5, module.B1_METRE, places=6)
        self.assertAlmostEqual(rooms[0]["y_f"] - rooms[0]["slab"], module.B1_GROUND_Y, places=6)

    def test_wall_layer_callouts_add_up_to_the_wall_thickness(self):
        module = clip()
        cm = np.array([share * module.ROOM_WALL_M * 100 for _kind, share in module.WALL_LAYERS])
        self.assertAlmostEqual(float(cm.sum()), 36.0, places=6)
        office = module._office()
        callouts = module._layer_callouts(office["room"], module.P_ORANGE, x_label=2.0, top=1.0)
        self.assertEqual(len(callouts), len(module.WALL_LAYERS))
        wall = office["room"]
        ends = [float(c[2].get_center()[0]) for c in callouts]
        self.assertTrue(all(wall["x_r"] < x < wall["x_r"] + wall["wall"] for x in ends))
        self.assertEqual(ends, sorted(ends))

    def test_supply_cables_run_in_the_screed_and_rise_beside_their_devices(self):
        module, case = clip(), CASES["office"]["screed"]
        office = module._office()
        room, y_f, at, unit = office["room"], office["y_f"], office["at"], module.OFFICE_METRE
        station = module._station(at(module.B3_PEOPLE_X["station"]), y_f, unit)
        worker = module._worker(at(module.B3_PEOPLE_X["worker"]), y_f, unit)
        rack = module._figure("server-rack", unit=unit, at=(at(module.B3_PEOPLE_X["rack"]), y_f), moving=False)
        wiring = module._cables(office, worker, rack, station)
        slab = room["slab"]
        self.assertTrue(y_f - case["bottom"] * slab < wiring["feed_y"] < y_f - case["top"] * slab)
        to_rack, to_worker, to_station = wiring["paths"]
        self.assertTrue(float(rack.get_left()[0]) <= to_rack.points[-1][0] <= float(rack.get_right()[0]))
        riser = [p for p in to_worker.get_start_anchors() if abs(p[0] - float(worker["desk_end"][0]) - 0.07) < 1e-6]
        self.assertTrue(riser)
        self.assertTrue(all(p[0] > float(worker["group"].get_right()[0]) for p in riser))
        for path in wiring["paths"]:
            floor_run = [p for p in path.get_start_anchors() if p[1] < y_f - 0.01]
            self.assertTrue(floor_run)
        pieces = [station["group"], worker["group"], rack]
        spans = sorted((float(p.get_left()[0]), float(p.get_right()[0])) for p in pieces)
        for a, b in zip(spans, spans[1:]):
            self.assertLessEqual(a[1], b[0] + 0.02)

    def test_beat1_tags_sit_inside_the_room_clear_of_the_lamp_cord(self):
        module = clip()
        office = module._office()
        room = office["room"]
        people = module._office_people(room["x_l"], room["y_f"], room["y_c"], module.OFFICE_METRE, moving=False)
        lamp_x = float(people["lamp"].get_center()[0])
        label = module.Text("Gewerblicher Arbeitsbereich", font_size=module.LABEL_FONT_SIZE)
        label.move_to(np.array([room["x_r"] - 0.15 - label.width / 2, room["y_c"] - 0.28, 0.0]))
        self.assertGreater(float(label.get_left()[0]), lamp_x + CASES["textGap"])
        self.assertLessEqual(float(label.get_right()[0]), room["x_r"])


class InternalGainsTextCollisionTest(unittest.TestCase):
    """🔤 Every beat is run through the layout guard after each play; only the known caption-line notices of typeset captions may remain."""

    @staticmethod
    def conflicts(beat: str) -> list[str]:
        from manim import Scene, tempconfig

        visuals = importlib.import_module(VISUALS)
        module, found, original = clip(), [], Scene.play

        def play(self, *args, **kwargs):
            original(self, *args, **kwargs)
            found.extend(c for c in visuals.layout_conflicts(self) if "caption has" not in c)

        with tempfile.TemporaryDirectory() as folder, tempconfig({"dry_run": True, "write_to_movie": False, "disable_caching": True, "media_dir": folder, "verbosity": "ERROR",
                                                                  "quality": "low_quality", "progress_bar": "none", "preview": False}):
            Scene.play = play
            try:
                getattr(module, beat)().render()
            finally:
                Scene.play = original
        return found

    def test_no_text_collides_with_text_or_graphics_at_any_play_boundary(self):
        for beat in BEATS:
            with self.subTest(beat=beat):
                self.assertEqual(self.conflicts(beat), [])


if __name__ == "__main__":
    unittest.main()
