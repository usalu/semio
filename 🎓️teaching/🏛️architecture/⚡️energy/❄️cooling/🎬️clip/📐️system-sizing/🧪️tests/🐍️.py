"""🧪 Cooling system sizing captions render with the course font."""
import ast
import importlib
import json
import os
import unittest
from unittest import mock
from pathlib import Path

CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")


class SizingCaptions(unittest.TestCase):
    """🔤 The authored English clause fits and renders through Manim and Pango."""

    def test_substitution_caption(self):
        tree = ast.parse((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"))
        scene = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat3_IsolateAirflow")
        assignment = next(node for node in scene.body if isinstance(node, ast.Assign) and any(isinstance(target, ast.Name) and target.id == "NARRATION" for target in node.targets))
        clauses = ast.literal_eval(assignment.value)
        caption = next(row[1] for row in clauses if row[0] == "substitute")
        self.assertEqual(caption, CASES["caption"])
        with unittest.mock.patch.dict(os.environ, {"SEMIO_TEACHING_LANGUAGE": "en"}):
            self.assertGreater(VISUALS.caption_bar(caption).width, 0)

    def test_english_clauses_render(self):
        tree = ast.parse((Path(__file__).parents[1] / "🐍️.py").read_text(encoding="utf-8"))
        for scene in (node for node in tree.body if isinstance(node, ast.ClassDef)):
            for assignment in (node for node in scene.body if isinstance(node, ast.Assign) and any(isinstance(target, ast.Name) and target.id == "NARRATION" for target in node.targets)):
                for key, english, _ in ast.literal_eval(assignment.value):
                    with self.subTest(scene=scene.name, clause=key):
                        self.assertGreater(VISUALS.caption_bar(english).width, 0)


class SizingChain(unittest.TestCase):
    """🔗 The numbers on screen follow one chain from the chart peak to the duct area."""

    def test_chain_matches_independent_arithmetic(self):
        chain = CASES["chain"]
        sizing = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.📐️system-sizing.🐍️")
        load = chain["areaM2"] * chain["glassShare"] * chain["blind"] * chain["gPerp"] * chain["irradianceWM2"]
        self.assertEqual(round(load, -1), chain["loadW"])
        self.assertEqual(sizing.W_SOLAR, chain["loadW"])
        self.assertAlmostEqual(sizing.Q_V_R_SOLAR, chain["loadW"] / 1000 / (1.2 * 1.0 * chain["supplyLiftK"]), places=6)
        self.assertEqual(round(sizing.Q_V_R_SOLAR, 3), chain["airflowM3S"])
        self.assertEqual(round(sizing.A_SOLAR, 4), chain["ductAreaM2"])

    def test_chart_peak_is_the_design_irradiance(self):
        solar = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.☀️solar-radiation.🐍️")
        _, peak = solar.clear_day_peak(solar.DESIGN_FACADE)
        self.assertEqual(round(peak, -1), CASES["chain"]["irradianceWM2"])

    def test_house_airflow_is_the_outdoor_air_of_the_minimum_air_change(self):
        sizing = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.📐️system-sizing.🐍️")
        case = CASES["outdoorAir"]
        self.assertAlmostEqual(case["volumeM3"] * case["airChangePerH"], case["flowM3H"])
        self.assertAlmostEqual(sizing.Q_V_R_OUTDOOR, case["flowM3H"] / 3600, places=6)
        self.assertEqual(round(sizing.Q_V_R_OUTDOOR, 3), case["flowM3S"])
        root = Path(sizing.__file__).resolve().parent
        for source in (root / "🐍️.py", root / "🔀️transitions" / "🔣️.json"):
            text = source.read_text(encoding="utf-8")
            for word in case["forbidden"]:
                self.assertNotIn(word, text)
        text = (root / "🐍️.py").read_text(encoding="utf-8")
        self.assertIn(case["narrationDe"], text)
        self.assertEqual(text.count(f'"{case["nameDe"]}")'), 2)


class SizingGeometry(unittest.TestCase):
    """📐 The office section, the roof unit with its zoom, the balance and the duct grids against independent arithmetic."""

    @classmethod
    def setUpClass(cls):
        cls.sizing = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.📐️system-sizing.🐍️")

    def test_room_unit_and_zoom_keep_true_metre(self):
        import numpy as np

        case = CASES["airRoom"]
        built = self.sizing.air_room()
        room, metre = built["room"], built["metre"]
        self.assertAlmostEqual(metre, case["metre"], places=6)
        self.assertAlmostEqual(room["w"] / metre, case["clearWM"], places=6)
        self.assertAlmostEqual(room["h"] / metre, case["clearHM"], places=6)
        ducts = self.sizing.air_ducts(built)
        self.assertAlmostEqual(ducts["unit"].width / metre, case["unitWidthM"], delta=0.01)
        self.assertAlmostEqual(ducts["unit"].height / metre, case["unitHeightM"], delta=0.01)
        inset = self.sizing.ahu_inset(built, ducts)
        self.assertAlmostEqual(inset["unit"].width / ducts["unit"].width, case["zoom"], delta=0.02)
        self.assertAlmostEqual(inset["metre"], metre * case["zoom"], places=6)
        x0, x1, y0, y1 = self.sizing.INSET_BOX
        for part in (inset["unit"], inset["coil"]):
            self.assertTrue(x0 <= part.get_left()[0] and part.get_right()[0] <= x1 and y0 <= part.get_bottom()[1] and part.get_top()[1] <= y1)
        bar = inset["scale"][0]
        self.assertAlmostEqual(float(np.linalg.norm(bar[0].get_end() - bar[0].get_start())), case["scaleBarM"] * inset["metre"], places=6)

    def test_ducts_connect_the_unit_the_diffuser_and_the_grille(self):
        import numpy as np

        case = CASES["airRoom"]
        built = self.sizing.air_room()
        room, metre, at = built["room"], built["metre"], built["at"]
        ducts = self.sizing.air_ducts(built)
        self.assertAlmostEqual(ducts["diffuser"].get_top()[1], room["y_c"], places=6)
        self.assertAlmostEqual(ducts["x_d"], float(at(case["diffuserM"], 0)[0]), places=6)
        shaft = np.array([p[:2] for p in ducts["supply"].get_vertices()])
        self.assertAlmostEqual(float(shaft[:, 1].min()), room["y_c"], places=6)
        extract = np.array([p[:2] for p in ducts["extract"].get_vertices()])
        grille = [float(at(0, m)[1]) for m in case["grilleM"]]
        at_wall = extract[np.abs(extract[:, 0] - room["x_l"]) < 1e-9][:, 1]
        self.assertAlmostEqual(float(at_wall.min()), grille[0], places=6)
        self.assertAlmostEqual(float(at_wall.max()), grille[1], places=6)
        self.assertLessEqual(float(ducts["unit"].get_bottom()[1]), built["roof_top"] + 1e-6)
        supply_jets, extract_jets = self.sizing.air_jets(built)
        for path in (*supply_jets, *extract_jets):
            pts = path.points
            self.assertTrue((pts[:, 0] >= room["x_l"] - 1e-6).all() and (pts[:, 0] <= room["x_r"] + 1e-6).all())
            self.assertTrue((pts[:, 1] >= room["y_f"] - 1e-6).all() and (pts[:, 1] <= room["y_c"] + 1e-6).all())

    def test_volume_flow_equation_and_coil_temperatures(self):
        import numpy as np

        case = CASES["air"]
        self.assertEqual((self.sizing.THETA_SUPPLY, self.sizing.THETA_ROOM), (case["supplyC"], case["roomC"]))
        self.assertEqual((self.sizing.CHW_SUPPLY_C, self.sizing.CHW_RETURN_C), (case["chilledSupplyC"], case["chilledReturnC"]))
        kw_per_flow = self.sizing.RHO_AIR * self.sizing.CP_AIR * self.sizing.D_THETA
        self.assertAlmostEqual(kw_per_flow, case["rhoKgM3"] * case["cpKjKgK"] * case["deltaK"], places=9)
        self.assertAlmostEqual(kw_per_flow, case["kwPerM3S"], places=9)
        self.assertAlmostEqual(kw_per_flow * case["qDemoM3S"], case["qDemoKw"], places=9)
        np.testing.assert_allclose(kw_per_flow * np.linspace(0.05, 0.2, 7), case["kwPerM3S"] * np.linspace(0.05, 0.2, 7))
        self.assertAlmostEqual(kw_per_flow * self.sizing.Q_V_R_SOLAR * 1000, self.sizing.W_SOLAR, delta=1.0)
        self.assertLess(self.sizing.CHW_RETURN_C, self.sizing.THETA_SUPPLY)

    def test_balance_levels_exactly_at_the_required_flow(self):
        import numpy as np

        case = CASES["balance"]
        self.assertAlmostEqual(self.sizing.balance_tilt(self.sizing.Q_V_R_SOLAR, self.sizing.Q_V_R_SOLAR), 0.0)
        self.assertAlmostEqual(self.sizing.Q_V_R_SOLAR, case["levelAt"], places=3)
        tilts = [self.sizing.balance_tilt(q, self.sizing.Q_V_R_SOLAR) for q in np.linspace(0, 0.2, 9)]
        self.assertTrue(all(a >= b for a, b in zip(tilts, tilts[1:])))
        self.assertAlmostEqual(tilts[0], case["maxTilt"])
        left, right = self.sizing.balance_ends(np.array(case["pivot"] + [0.0]), case["maxTilt"], case["half"])
        self.assertAlmostEqual(float(np.linalg.norm(right - left)), 2 * case["half"], places=9)
        self.assertAlmostEqual(float(np.arctan2(left[1] - right[1], right[0] - left[0])), case["maxTilt"], places=9)
        np.testing.assert_allclose((left + right) / 2, case["pivot"] + [0.0], atol=1e-12)

    def test_duct_grids_follow_the_areas(self):
        import numpy as np

        case = CASES["duct"]
        for area in (case["outdoorAreaM2"], case["solarAreaM2"]):
            self.assertAlmostEqual(2000 * np.sqrt(area / np.pi), {case["outdoorAreaM2"]: case["outdoorDiameterMm"], case["solarAreaM2"]: case["solarDiameterMm"]}[area] / 1.0, delta=1.0)
        radius = lambda a: np.sqrt(a / np.pi) * self.sizing.DUCT_UNITS_PER_M
        counts = [len(self.sizing.duct_grid(radius(a))) for a in (case["outdoorAreaM2"], case["solarAreaM2"])]
        self.assertAlmostEqual(counts[1] / counts[0], case["solarAreaM2"] / case["outdoorAreaM2"], delta=case["countTolerance"] * case["solarAreaM2"] / case["outdoorAreaM2"])
        for a, n in zip((case["outdoorAreaM2"], case["solarAreaM2"]), counts):
            cell = self.sizing.DUCT_PITCH ** 2 * np.sqrt(3) / 2
            self.assertAlmostEqual(n * cell, np.pi * radius(a) ** 2, delta=0.12 * np.pi * radius(a) ** 2)
        grid = self.sizing.duct_grid(radius(case["solarAreaM2"]))
        self.assertTrue((np.hypot(grid[:, 0], grid[:, 1]) <= radius(case["solarAreaM2"])).all())


class SizingBeat2Layout(unittest.TestCase):
    """🧭 Beat 2 ducts, blind, formula clearance and right-hand grid against independent numpy / PIL geometry."""

    @classmethod
    def setUpClass(cls):
        cls.sizing = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.📐️system-sizing.🐍️")
        cls.case = CASES["beat2Layout"]
        cls.built = cls.sizing.air_room()
        cls.ducts = cls.sizing.air_ducts(cls.built)

    @staticmethod
    def outline(polygon):
        import numpy as np

        return np.array([p[:2] for p in polygon.get_vertices()])

    @staticmethod
    def crosses(a, b, c, d) -> bool:
        def side(p, q, r):
            return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

        return side(a, b, c) * side(a, b, d) < 0 and side(c, d, a) * side(c, d, b) < 0

    def assert_simple_axis_aligned(self, pts):
        import numpy as np

        n = len(pts)
        edges = [(pts[i], pts[(i + 1) % n]) for i in range(n)]
        for start, end in edges:
            self.assertTrue(abs(start[0] - end[0]) < 1e-9 or abs(start[1] - end[1]) < 1e-9)
            self.assertGreater(float(np.linalg.norm(end - start)), 1e-6)
        for i in range(n):
            for j in range(i + 2, n):
                if i == 0 and j == n - 1:
                    continue
                self.assertFalse(self.crosses(*edges[i], *edges[j]), f"edges {i} and {j} cross")

    def shoelace(self, pts) -> float:
        import numpy as np

        x, y = pts[:, 0], pts[:, 1]
        return float(abs(np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1))) / 2)

    def raster_area(self, pts) -> float:
        from PIL import Image, ImageDraw

        scale = self.case["rasterPxPerUnit"]
        low = pts.min(axis=0)
        size = np_ceil((pts.max(axis=0) - low) * scale) + 2
        image = Image.new("1", (int(size[0]), int(size[1])), 0)
        ImageDraw.Draw(image).polygon([tuple(((p - low) * scale + 1).tolist()) for p in pts], fill=1)
        return float(np_asarray(image).sum()) / scale ** 2

    def test_ducts_are_one_simple_constant_width_pipe(self):
        import numpy as np

        room, half = self.built["room"], self.sizing.DUCT_H
        d = self.ducts
        x_ar, x_al = float(d["coil"].get_right()[0]), float(d["unit"].get_left()[0])
        y_g = float(self.built["at"](0, 2.175)[1])
        centre = {"extract": abs(room["x_l"] - d["x_e"]) + abs(d["port_y"] - y_g) + abs(x_al - d["x_e"]),
                  "supply": abs(d["x_d"] - x_ar) + abs(d["port_y"] - room["y_c"])}
        for name, length in centre.items():
            pts = self.outline(d[name])
            with self.subTest(duct=name):
                self.assert_simple_axis_aligned(pts)
                self.assertAlmostEqual(self.shoelace(pts), length * half, delta=self.case["areaTolerance"] * length * half)
                self.assertAlmostEqual(self.raster_area(pts), length * half, delta=self.case["areaTolerance"] * length * half * 2)

    def test_extract_duct_stays_outside_room_and_wall_except_the_grille_leg(self):
        room, d = self.built["room"], self.ducts
        pts, roof = self.outline(d["extract"]), self.built["roof_top"]
        grille = [float(self.built["at"](0, m)[1]) for m in CASES["airRoom"]["grilleM"]]
        self.assertLessEqual(float(pts[:, 0].max()), room["x_l"] + 1e-9)
        for x, y in pts:
            if x > room["x_l"] - room["wall"] + 1e-9:
                self.assertTrue(grille[0] - 1e-9 <= y <= grille[1] + 1e-9 or y >= roof - 1e-9, f"({x:.3f}, {y:.3f}) lies in the wall")
        self.assertAlmostEqual(float(pts[:, 0].min()), d["x_e"] - self.sizing.DUCT_H / 2, places=9)
        self.assertAlmostEqual(float(pts[pts[:, 1] > roof][:, 0].max()), float(d["unit"].get_left()[0]), places=9)

    def test_blind_hangs_at_the_window_and_is_no_longer_than_opening_plus_head(self):
        room, metre = self.built["room"], self.built["metre"]
        window = room["windows"][0]
        blind = self.sizing.sun_blind(room, metre)
        group = blind["group"]
        opening = (window["lintel"] - window["sill"]) / metre
        self.assertAlmostEqual(opening, self.case["openingM"], places=6)
        self.assertLessEqual(float(group.get_top()[1]), window["lintel"] + self.case["headM"] * metre + 1e-6)
        self.assertGreaterEqual(float(group.get_bottom()[1]), window["sill"] - 1e-6)
        self.assertLessEqual((float(group.get_top()[1]) - float(group.get_bottom()[1])) / metre, opening + self.case["headM"] + 1e-6)
        standoff = (float(blind["head"].get_left()[0]) - (room["x_r"] + room["wall"])) / metre
        self.assertGreaterEqual(standoff, -1e-9)
        self.assertLessEqual(standoff, self.case["blindStandoffMaxM"])

    def test_formula_box_clears_the_floor_slab(self):
        room = self.built["room"]
        _eq, box, _items = self.sizing.volume_flow_panel()
        self.assertGreaterEqual(float(room["group"].get_bottom()[1]) - float(box.get_top()[1]), self.case["floorGapMin"])

    def test_right_hand_grid_is_padded_aligned_and_collision_free(self):
        from manim import ValueTracker

        sizing, case = self.sizing, self.case
        x0, x1, y0, y1 = sizing.INSET_BOX
        side = sizing.side_panels(ValueTracker(0.1), ValueTracker(sizing.D_THETA))
        inset = sizing.ahu_inset(self.built, self.ducts)
        labels = sizing.ahu_labels(inset)
        box = lambda m: (float(m.get_left()[0]), float(m.get_right()[0]), float(m.get_bottom()[1]), float(m.get_top()[1]))
        inside = lambda inner, outer, pad: inner[0] - outer[0] >= pad - 1e-9 and outer[1] - inner[1] >= pad - 1e-9 and inner[2] - outer[2] >= pad - 1e-9 and outer[3] - inner[3] >= pad - 1e-9
        _eq, panel_box, _items = sizing.volume_flow_panel()
        frames = {"zoom": box(inset["card"]), "temp_supply": box(side["t_supply"][0]), "temp_room": box(side["t_room"][0]),
                  "rho": box(side["rho"][0]), "cp": box(side["cp"][0]), "flow": box(side["q_card"][0])}
        zoom_texts = [inset["title"], *inset["scale"][1:], labels["zuluft"], labels["chw"], labels["outdoor"]]
        for text in zoom_texts:
            self.assertTrue(inside(box(text), frames["zoom"], case["minPad"]), f"zoom text {box(text)} too close to the card")
        for frame, contents in side["texts"]:
            for content in contents:
                self.assertTrue(inside(box(content), box(frame), case["minPad"]), f"{box(content)} too close to {box(frame)}")
        lift = box(side["delta_read"])
        self.assertGreaterEqual(lift[0] - frames["temp_supply"][1], case["minGap"])
        self.assertGreaterEqual(frames["temp_room"][0] - lift[1], case["minGap"])
        self.assertGreaterEqual(frames["zoom"][2] - lift[3], case["minGap"])
        arrow = box(side["temp_arrow"])
        self.assertGreaterEqual(lift[2] - arrow[3], 0.05)
        rows = [frames["zoom"], frames["temp_supply"], frames["rho"]]
        for upper, lower in zip(rows, rows[1:]):
            self.assertGreaterEqual(upper[2] - lower[3], case["minGap"] - 1e-9)
        self.assertGreaterEqual(frames["rho"][0] - x0, -1e-9)
        self.assertAlmostEqual(frames["cp"][0] - frames["rho"][1], sizing.SIDE_GAP, places=9)
        self.assertAlmostEqual(frames["temp_supply"][3], frames["temp_room"][3], places=9)
        self.assertAlmostEqual(frames["rho"][2], frames["flow"][2], places=9)
        self.assertAlmostEqual(frames["cp"][3], frames["flow"][3], places=9)
        self.assertGreaterEqual(frames["rho"][2] - float(panel_box.get_top()[1]), case["minGap"])
        fixed = [*zoom_texts, side["delta_read"], side["t_supply"][1], side["t_room"][1]]
        for shown in ([side["rho"][1], side["cp"][1]], [side["q_card"][1], side["q_live"], side["q_cool"]]):
            texts = [box(t) for t in (*fixed, *shown)]
            for i, a in enumerate(texts):
                for b in texts[i + 1:]:
                    self.assertFalse(min(a[1], b[1]) - max(a[0], b[0]) > 0 and min(a[3], b[3]) - max(a[2], b[2]) > 0, f"{a} overlaps {b}")


def np_asarray(image):
    import numpy as np

    return np.asarray(image, dtype=np.uint8)


def np_ceil(values):
    import numpy as np

    return np.ceil(values)


class SizingTextCollisions(unittest.TestCase):
    """🔤 No text of Beat 2 or Beat 3 overlaps other text, leaves the frame, enters the formula or caption zone or has a plain line through it — the bounding boxes of the layout guard measured at the end of every animation."""

    @staticmethod
    def collisions(class_name: str) -> list[str]:
        import tempfile

        from manim import tempconfig

        module = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.📐️system-sizing.🐍️")
        rules = CASES["layout"]
        found: list[str] = []

        def collect(scene, label=""):
            for issue in VISUALS.layout_conflicts(scene):
                second = issue.split(" × ")[-1]
                if issue.startswith(tuple(rules["blockingPrefixes"])) and not second.startswith(tuple(rules["ignoreSecond"])):
                    found.append(f"{class_name}: {issue}")
            return []

        original = VISUALS.check_layout
        VISUALS.check_layout = collect
        VISUALS._install_play_probe()
        try:
            with tempfile.TemporaryDirectory() as media, tempconfig({"quality": "low_quality", "frame_rate": 6, "write_to_movie": False, "dry_run": True,
                                                                     "media_dir": media, "disable_caching": True, "verbosity": "ERROR", "progress_bar": "none"}):
                getattr(module, class_name)().render()
        finally:
            VISUALS.check_layout = original
        return sorted(set(found))

    def test_beat2_has_no_text_collisions(self):
        self.assertEqual(self.collisions("Beat2_VolumeFlowEquation"), [])

    def test_beat3_has_no_text_collisions(self):
        self.assertEqual(self.collisions("Beat3_IsolateAirflow"), [])


class SizingFormulaGraphics(unittest.TestCase):
    """🎯 Rings stay on their side of the fraction line and the balance stands on a foot under its beam."""

    @classmethod
    def setUpClass(cls):
        cls.sizing = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.❄️cooling.🎬️clip.📐️system-sizing.🐍️")

    def test_rings_never_cross_the_fraction_line(self):
        from manim import Line, Square, UP, VGroup

        fraction = VGroup(Square(0.4).shift(0.25 * UP), Line([-1, 0, 0], [1, 0, 0]), Square(0.4).shift(-0.25 * UP))
        rings = self.sizing.fraction_rings(fraction, {"top": (fraction[0], self.sizing.P_RED), "bottom": (fraction[2], self.sizing.P_CYAN)})
        gap = CASES["rings"]["minGap"]
        self.assertGreater(float(rings["top"].get_bottom()[1]), gap)
        self.assertLess(float(rings["bottom"].get_top()[1]), -gap)
        for key, term in (("top", fraction[0]), ("bottom", fraction[2])):
            self.assertTrue(rings[key].get_left()[0] < term.get_left()[0] and term.get_right()[0] < rings[key].get_right()[0])

    def test_balance_stand_joins_beam_and_foot(self):
        import numpy as np

        case, stand = CASES["balance"], self.sizing.balance_stand()
        self.assertEqual(([*self.sizing.BALANCE_PIVOT[:2]], self.sizing.BALANCE_HALF), (case["pivot"], case["half"]))
        self.assertAlmostEqual(float(stand.get_top()[1]), case["pivot"][1], delta=0.05)
        self.assertAlmostEqual(float(stand.get_bottom()[1]), case["footY"], delta=0.01)
        self.assertLess(float(stand[2].get_bottom()[1]) - float(stand[0].get_top()[1]), 0.01)
        lowest = case["pivot"][1] - case["half"] * float(np.sin(case["maxTilt"])) - self.sizing.BALANCE_DROP - self.sizing.PAN_H
        self.assertGreater(lowest, case["captionTopY"])


if __name__ == "__main__":
    unittest.main()
