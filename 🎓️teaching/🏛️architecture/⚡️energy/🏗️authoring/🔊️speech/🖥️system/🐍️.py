"""🖥️ Offline voice of the host computer behind the speech backend interface: no key, no network, no library.

macOS speaks through ``say``, Linux through ``espeak-ng``, Windows through ``System.Speech`` in PowerShell. The tool and
the voice of each language come from ``🔣️.json``; ``TTS_BACKEND=system`` chooses this backend explicitly.

1. ``SystemBackend.command`` builds one process call per clause (text on stdin, WAV on disk).
2. ``SystemBackend.synthesize`` returns ``(path, skipped)`` like the cloud backend.
3. ``unavailable_message`` is the bilingual report of a missing backend.

See https://developer.apple.com/documentation/avfoundation/speech_synthesis and https://github.com/espeak-ng/espeak-ng.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Callable, Mapping, Optional

_DATA = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
BACKEND_VARIABLE: str = _DATA["backendVariable"]
_WINDOWS_SCRIPT = (
    "[Console]::InputEncoding=[Text.Encoding]::UTF8;Add-Type -AssemblyName System.Speech;"
    "$s=New-Object System.Speech.Synthesis.SpeechSynthesizer;"
    "$s.SelectVoiceByHints([Speech.Synthesis.VoiceGender]::NotSet,[Speech.Synthesis.VoiceAge]::NotSet,0,[Globalization.CultureInfo]::GetCultureInfo($env:SEMIO_SPEECH_VOICE));"
    "$s.SetOutputToWaveFile($env:SEMIO_SPEECH_OUT);$s.Speak([Console]::In.ReadToEnd());$s.Dispose()"
)


def _language(language: str) -> str:
    if language not in _DATA["unavailable"]:
        raise ValueError(f"An explicit supported speech language is required: {language!r}")
    return language


def unavailable_message(language: str) -> str:
    """📣 What a missing speech backend needs, in ``language``."""
    return _DATA["unavailable"][_language(language)]


def silent_render_notice(language: str, directory: Path) -> str | None:
    """🔕 Tell a render that will be silent why, or ``None`` when recordings of ``language`` exist beneath ``directory``."""
    directory = Path(directory)
    if directory.is_dir() and next(directory.rglob("clause_*"), None) is not None:
        return None
    return _DATA["silentRender"][_language(language)].format(language=language, directory=directory) + "\n" + unavailable_message(language)


class SystemBackend:
    """🔌 One speech tool of this computer for one language."""

    def __init__(self, language: str, *, platform: str | None = None, which: Callable[[str], Optional[str]] = shutil.which,
                 environ: Mapping[str, str] | None = None) -> None:
        self.language = _language(language)
        self.platform = platform or sys.platform
        if self.platform not in _DATA["platforms"]:
            raise ValueError(f"No system speech is described for platform {self.platform!r}")
        entry = _DATA["platforms"][self.platform]
        environment = os.environ if environ is None else environ
        self.tool_name: str = entry["tool"]
        self.tool = which(self.tool_name) or (which(f"{self.tool_name}.exe") if self.platform == "win32" else None)
        self.voice: str = (environment.get(_DATA["voiceVariables"][language]) or "").strip() or entry["voices"][language]
        self.model = f"system:{self.tool_name}"

    @property
    def available(self) -> bool:
        return self.tool is not None

    def missing_message(self) -> str:
        return _DATA["toolMissing"][self.language].format(tool=self.tool_name, platform=self.platform)

    def command(self, output: Path, voice: str | None = None) -> tuple[list[str], bool]:
        """🧰 Process call and whether the text goes through stdin."""
        output, voice = str(output), voice or self.voice
        if self.platform == "darwin":
            return [self.tool, "-v", voice, "-f", "-", "-o", output, "--file-format=WAVE", "--data-format=LEI16@24000"], True
        if self.platform == "linux":
            return [self.tool, "-v", voice, "--stdin", "-w", output], True
        return [self.tool, "-NoProfile", "-NonInteractive", "-Command", _WINDOWS_SCRIPT], True

    def synthesize(self, text: str, output_path: Path, *, voice: str | None = None) -> tuple[Optional[str], bool]:
        """🎤 Speak ``text`` into ``output_path`` (WAV); ``(None, True)`` when the tool or the text is absent."""
        if not self.available or not text.strip():
            return None, True
        output_path = Path(output_path).with_suffix(".wav")
        output_path.parent.mkdir(parents=True, exist_ok=True)
        argv, _ = self.command(output_path, voice)
        environment = {**os.environ, "SEMIO_SPEECH_OUT": str(output_path), "SEMIO_SPEECH_VOICE": voice or self.voice}
        process = subprocess.run(argv, input=text.strip().encode("utf-8"), capture_output=True, timeout=300, check=False, env=environment)
        if process.returncode != 0 or not output_path.is_file() or output_path.stat().st_size <= 44:
            output_path.unlink(missing_ok=True)
            raise RuntimeError(f"{self.tool_name} failed with exit code {process.returncode}: {process.stderr.decode('utf-8', 'replace').strip()[:300]}")
        return str(output_path), False
