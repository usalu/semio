"""🖥️ Offline system speech: per-platform commands, explicit backend choice, bilingual report, real audio on this host."""

from __future__ import annotations

import importlib
import json
import os
import shutil
import sys
import tempfile
import unittest
import wave
from pathlib import Path
from unittest import mock

import jsonschema

SYSTEM = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🖥️system.🐍️")
SPEECH = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🐍️")
CASES = json.loads(Path(__file__).with_name("🔣️.cases.json").read_text(encoding="utf-8"))
DATA_DIR = Path(SYSTEM.__file__).parent


class CommandTest(unittest.TestCase):
    def test_data_matches_its_schema(self):
        jsonschema.validate(json.loads((DATA_DIR / "🔣️.json").read_text(encoding="utf-8")), json.loads((DATA_DIR / "🧬️schema.json").read_text(encoding="utf-8")))

    def test_every_platform_speaks_both_languages(self):
        for case in CASES["commands"]:
            with self.subTest(platform=case["platform"], language=case["language"]):
                backend = SYSTEM.SystemBackend(case["language"], platform=case["platform"], which=lambda _name, tool=case["tool"]: tool, environ={})
                argv, stdin = backend.command(Path("OUT.wav"))
                self.assertEqual(stdin, case["stdin"])
                if "argv" in case:
                    self.assertEqual(argv, case["argv"])
                else:
                    self.assertEqual(argv[0], case["tool"])
                    self.assertEqual(backend.voice, case["voice"])

    def test_voice_variable_overrides_the_voice(self):
        override = CASES["voiceOverride"]
        backend = SYSTEM.SystemBackend(override["language"], platform="darwin", which=lambda _name: "/usr/bin/say", environ={override["variable"]: override["value"]})
        self.assertEqual(backend.voice, override["value"])
        self.assertIn(override["value"], backend.command(Path("OUT.wav"))[0])

    def test_no_language_and_no_platform_are_assumed(self):
        with self.assertRaises(ValueError):
            SYSTEM.SystemBackend("fr", platform="darwin", which=lambda _name: "/usr/bin/say", environ={})
        with self.assertRaises(ValueError):
            SYSTEM.SystemBackend("de", platform=CASES["unknownPlatform"], which=lambda _name: None, environ={})

    def test_missing_tool_makes_the_backend_unavailable(self):
        backend = SYSTEM.SystemBackend("en", platform="darwin", which=lambda _name: None, environ={})
        self.assertFalse(backend.available)
        self.assertEqual(backend.synthesize("text", Path("out"))[0], None)
        self.assertTrue(backend.synthesize("text", Path("out"))[1])


class SelectionTest(unittest.TestCase):
    def test_backend_is_chosen_explicitly(self):
        with mock.patch.object(SPEECH, "_load_dotenv_file"), mock.patch.dict(os.environ, {"TTS_BACKEND": "system"}):
            self.assertIsInstance(SPEECH.resolve_backends("de")[0], SYSTEM.SystemBackend)
        with mock.patch.object(SPEECH, "_load_dotenv_file"), mock.patch.dict(os.environ, {"TTS_BACKEND": "cloud"}):
            self.assertIsInstance(SPEECH.resolve_backends("de")[0], SPEECH._SpeechBackend)
        with mock.patch.object(SPEECH, "_load_dotenv_file"), mock.patch.dict(os.environ, {"TTS_BACKEND": "carrier-pigeon"}):
            with self.assertRaises(SPEECH.SpeechError):
                SPEECH.resolve_backends("de")

    def test_system_backend_needs_a_language(self):
        with mock.patch.object(SPEECH, "_load_dotenv_file"), mock.patch.dict(os.environ, {"TTS_BACKEND": "system"}):
            with self.assertRaises(ValueError):
                SPEECH.resolve_backends(None)

    def test_missing_backend_is_reported_in_both_languages_with_the_fix(self):
        for language, needles in (("en", ("TTS_API_KEY", "TTS_BACKEND=system", "never invents")), ("de", ("TTS_API_KEY", "TTS_BACKEND=system", "erfindet keinen"))):
            with self.subTest(language=language):
                message = SYSTEM.unavailable_message(language)
                for needle in needles:
                    self.assertIn(needle, message)
        with self.assertRaises(ValueError):
            SYSTEM.unavailable_message("fr")

    def test_unavailable_backend_synthesizes_nothing_and_says_so(self):
        with tempfile.TemporaryDirectory() as root, mock.patch.object(SPEECH, "_load_dotenv_file"), \
                mock.patch.dict(os.environ, {"TTS_API_KEY": "", "OPENROUTER_API_KEY": "", "TTS_BACKEND": "cloud"}):
            with self.assertRaises(SPEECH.SpeechUnavailable) as raised:
                SPEECH.require_backend("en")
            self.assertIn("TTS_API_KEY", str(raised.exception))
            self.assertIn("TTS_BACKEND=system", str(raised.exception))


class SilentRenderTest(unittest.TestCase):
    def test_a_render_without_recordings_says_why_in_its_language(self):
        with tempfile.TemporaryDirectory() as root:
            for language, needle in (("en", "has no voice track"), ("de", "keine Tonspur")):
                with self.subTest(language=language):
                    message = SYSTEM.silent_render_notice(language, Path(root))
                    self.assertIn(needle, message)
                    self.assertIn("script.ts speech --language " + language, message)
                    self.assertIn("TTS_BACKEND=system", message)
            (Path(root) / "en" / "owner" / "beat_1_clauses").mkdir(parents=True)
            (Path(root) / "en" / "owner" / "beat_1_clauses" / "clause_00.wav").write_bytes(b"RIFF")
            self.assertIsNone(SYSTEM.silent_render_notice("en", Path(root)))


@unittest.skipUnless(sys.platform == "darwin" and shutil.which("say"), "the real voice test needs macOS say")
class RealVoiceTest(unittest.TestCase):
    def test_both_languages_produce_playable_audio_with_a_length_that_grows_with_the_text(self):
        with tempfile.TemporaryDirectory() as root:
            for language, text in zip(("de", "en"), CASES["texts"]):
                with self.subTest(language=language):
                    backend = SYSTEM.SystemBackend(language)
                    path, skipped = backend.synthesize(text, Path(root) / f"{language}.wav")
                    self.assertFalse(skipped)
                    with wave.open(path, "rb") as audio:
                        seconds = audio.getnframes() / audio.getframerate()
                    self.assertGreater(seconds, 1.0)
                    longer, _ = backend.synthesize(text + " " + text, Path(root) / f"{language}-long.wav")
                    with wave.open(longer, "rb") as audio:
                        self.assertGreater(audio.getnframes() / audio.getframerate(), seconds * 1.6)
                    self.assertAlmostEqual(SPEECH.probe_duration(Path(path)), seconds, places=3)


if __name__ == "__main__":
    unittest.main()
