"""🎚️ Subtitles last as long as their recording plus a breath, and the report names pauses, cuts and missing clauses."""

import importlib
import json
import os
import sys
import types
import unittest
from pathlib import Path
from unittest import mock

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
PACING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🎚️pacing.🐍️")
VISUALS = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))


class PacingTest(unittest.TestCase):
    def setUp(self):
        environment = mock.patch.dict(os.environ, {"SEMIO_TEACHING_LANGUAGE": "de"})
        environment.start()
        self.addCleanup(environment.stop)

    def test_report_measures_pauses_and_names_problems(self):
        for case in CASES["report"]:
            with self.subTest(case["name"]):
                report = PACING.pacing([tuple(row) for row in case["rows"]], case["marks"])
                self.assertEqual([entry.get("problem") for entry in report], case["problems"])
                for entry, pause in zip(report, case["pauses"]):
                    if pause is not None:
                        self.assertAlmostEqual(entry["pause"], pause)

    def test_report_names_scenes_that_ignore_their_recording(self):
        for case in CASES["unloaded"]:
            with self.subTest(case["name"]):
                rows = {name: [tuple(row) for row in clauses] for name, clauses in case["rows"].items()}
                self.assertEqual(PACING.unloaded(rows, case["timing"]), case["scenes"])

    def test_every_clip_of_every_video_loads_its_measured_timing(self):
        manifest = json.loads((ROOT / "🎓️teaching/🏛️architecture/⚡️energy/🎬️clip/🔣️.json").read_text(encoding="utf-8"))
        scripts = {segment["script"] for video in manifest["videos"] for chapter in video["chapters"] for segment in chapter["segments"] if segment["script"].startswith("🏛️architecture/⚡️energy/")}
        self.assertGreater(len(scripts), 20)
        for script in sorted(scripts):
            with self.subTest(script):
                self.assertTrue("load_vo_timing(_VO_TIMING)" in (ROOT / "🎓️teaching" / script).read_text(encoding="utf-8"))

    def test_subtitle_waits_for_the_recording(self):
        narration = [("a", CASES["clause"], CASES["clause"])]
        for case in CASES["hold"]:
            with self.subTest(case["name"]), mock.patch.object(VISUALS, "_VO_TIMING", {"Beat": {"a": case["speech"]}}):
                scene = types.SimpleNamespace(vo_beat_id="Beat", _vo_caption_t0=0.0, renderer=types.SimpleNamespace(time=case["shown"]), mobjects=[],
                                              TOPIC_ENDS=("a",) if case["topicEnd"] else (), wait=lambda seconds, **_: None)
                self.assertAlmostEqual(VISUALS.hold_for(scene, narration, "a"), case["wait"], places=2)

    def test_without_recording_the_reading_floor_stays(self):
        narration = [("a", CASES["clause"], CASES["clause"])]
        scene = types.SimpleNamespace(vo_beat_id="Beat", _vo_caption_t0=0.0, renderer=types.SimpleNamespace(time=0.0), mobjects=[], wait=lambda seconds, **_: None)
        with mock.patch.object(VISUALS, "_VO_TIMING", {}):
            self.assertGreaterEqual(VISUALS.hold_for(scene, narration, "a"), VISUALS.subtitle_read_seconds(narration, "a"))


if __name__ == "__main__":
    unittest.main()
