"""🎙️ Speech synthesis driver: recordings land exactly where the renderer resolves them, in each language, with measured timing."""

from __future__ import annotations

import contextlib
import importlib
import io
import json
import os
import tempfile
import unittest
import wave
from pathlib import Path
from unittest import mock

SYNTH = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🎙️synthesize.🐍️")
SPEECH = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🐍️")
RUNTIME = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.⚙️runtime.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))


class FakeBackend:
    model, voice, available = "fake", "fake", True

    def synthesize(self, text, output_path, *, voice=None):
        path = Path(output_path).with_suffix(".wav")
        path.parent.mkdir(parents=True, exist_ok=True)
        with wave.open(str(path), "wb") as audio:
            audio.setnchannels(1)
            audio.setsampwidth(2)
            audio.setframerate(8000)
            audio.writeframes(b"\0\0" * int(8000 * CASES["fakeSeconds"]))
        return str(path), False


class SynthesizeTest(unittest.TestCase):
    def run_in(self, root: str, language: str):
        with mock.patch.dict(os.environ, {"SEMIO_TEACHING_OUTPUT_ROOT": root}), mock.patch.object(SPEECH, "resolve_backends", return_value=[FakeBackend()]):
            return SYNTH.synthesize_segments([CASES["segment"]], language=language)

    def test_recordings_are_found_by_the_renderer_in_both_languages_and_stay_apart(self):
        with tempfile.TemporaryDirectory() as root:
            for language in CASES["languages"]:
                with self.subTest(language=language):
                    self.run_in(root, language)
                    with mock.patch.dict(os.environ, {"SEMIO_TEACHING_OUTPUT_ROOT": root}):
                        found = RUNTIME.source_narration(CASES["segment"], language=language)
                        directory = RUNTIME.source_speech_root(RUNTIME.teaching_root(Path(RUNTIME.__file__)) / CASES["segment"]["script"], language=language)
                    self.assertTrue(found)
                    self.assertTrue(all(path.parent == directory / f"{CASES['owner']}_clauses" and path.is_file() for _, path in found))
            with mock.patch.dict(os.environ, {"SEMIO_TEACHING_OUTPUT_ROOT": root}):
                directories = {RUNTIME.source_speech_root(RUNTIME.teaching_root(Path(RUNTIME.__file__)) / CASES["segment"]["script"], language=language) for language in CASES["languages"]}
            self.assertEqual(len(directories), 2)

    def test_measured_lengths_are_written_for_hold_for(self):
        with tempfile.TemporaryDirectory() as root:
            results = self.run_in(root, "en")
            timing = json.loads((Path(next(iter(results.values()))[0][1]).parent.parent / "timing.json").read_text(encoding="utf-8"))
            beat = timing["beats"][CASES["segment"]["scene"]]
            self.assertTrue(beat)
            self.assertTrue(all(abs(seconds - CASES["fakeSeconds"]) < 0.01 for seconds in beat.values()))

    def test_unchanged_recordings_are_reused(self):
        with tempfile.TemporaryDirectory() as root:
            self.run_in(root, "de")
            with mock.patch.object(FakeBackend, "synthesize", side_effect=AssertionError("re-synthesized")):
                self.run_in(root, "de")

    def test_missing_backend_exits_with_the_bilingual_instruction(self):
        for language, needle in (("en", "never invents"), ("de", "erfindet keinen")):
            with self.subTest(language=language), tempfile.TemporaryDirectory() as root, \
                    mock.patch.dict(os.environ, {"TTS_API_KEY": "", "OPENROUTER_API_KEY": "", "TTS_BACKEND": "cloud"}), \
                    mock.patch.object(SPEECH, "_load_dotenv_file"):
                errors = io.StringIO()
                with contextlib.redirect_stderr(errors):
                    code = SYNTH.main(["--language", language, "--video", "physical_fundamentals", "--output-root", root])
                self.assertEqual(code, 3)
                self.assertIn(needle, errors.getvalue())
                self.assertIn("TTS_BACKEND=system", errors.getvalue())

    def test_clauses_longer_than_their_measured_window_are_sped_up_to_fit_and_others_stay(self):
        fit = CASES["fit"]
        with tempfile.TemporaryDirectory() as root:
            self.run_in(root, "en")
            with mock.patch.dict(os.environ, {"SEMIO_TEACHING_OUTPUT_ROOT": root}):
                script = RUNTIME.teaching_root(Path(RUNTIME.__file__)) / CASES["segment"]["script"]
                directory = RUNTIME.source_speech_root(script, language="en") / f"{CASES['owner']}_clauses"
                narration = RUNTIME.narration_rows(script, CASES["segment"]["scene"])
                for index in range(len(narration)):
                    path = directory / f"clause_{index:02d}.wav"
                    with wave.open(str(path), "wb") as audio:
                        audio.setnchannels(1)
                        audio.setsampwidth(2)
                        audio.setframerate(8000)
                        audio.writeframes(b"\0\0" * int(8000 * fit["clauseSeconds"]))
                keys = [row[0] for row in narration]
                marks = {key: {"start": 0.0, "window": fit["window"] if position == 0 else 10.0} for position, key in enumerate(keys)}
                trace = SYNTH._runtime.source_trace_path(CASES["segment"], Path(root)).parent
                trace.mkdir(parents=True, exist_ok=True)
                (trace / "🔣️.json").write_text(json.dumps({"beats": {CASES["segment"]["scene"]: marks}}), encoding="utf-8")
                changed = SYNTH.fit_to_windows([CASES["segment"]], language="en", trace_root=Path(root), margin=fit["margin"], limit=fit["limit"])
                self.assertEqual([item[0] for item in changed], [keys[0]])
                self.assertLessEqual(SPEECH.probe_duration(directory / "clause_00.wav"), fit["window"] + 0.02)
                self.assertGreater(SPEECH.probe_duration(directory / "clause_00.wav"), fit["window"] - fit["tolerance"] - fit["margin"] - 0.2)
                self.assertAlmostEqual(SPEECH.probe_duration(directory / "clause_01.wav"), fit["clauseSeconds"], delta=fit["tolerance"])
                marks[keys[0]]["window"] = fit["tooLongWindow"]
                (trace / "🔣️.json").write_text(json.dumps({"beats": {CASES["segment"]["scene"]: marks}}), encoding="utf-8")
                with self.assertRaises(RuntimeError):
                    SYNTH.fit_to_windows([CASES["segment"]], language="en", trace_root=Path(root), margin=fit["margin"], limit=fit["limit"])

    def test_language_is_required(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            SYNTH.main(["--video", "physical_fundamentals"])


if __name__ == "__main__":
    unittest.main()
