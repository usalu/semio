"""🎙️ Synthesize the clause recordings of whole teaching videos where the renderer looks for them.

``render`` only attaches existing recordings; this command makes them. For every source scene of the selected videos it speaks
each clause of the explicit language into ``speech/<language>/<source>/<beat>_clauses`` beneath the output root and writes the
measured lengths to ``timing.json`` so ``hold_for`` leaves room for the speech.

1. ``require_backend`` stops with the bilingual instruction when nothing can speak.
2. ``synthesize_segments`` speaks and measures every clause, reusing unchanged recordings.
3. The next ``render`` with the same language and output root picks the recordings up.
"""

from __future__ import annotations

import argparse
import importlib
import json
import os
import re
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))

_speech = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🐍️")
_runtime = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.⚙️runtime.🐍️")


def synthesize_segments(segments: list[dict], *, language: str) -> dict[str, list[tuple[str, Path | None, float]]]:
    """🗣️ Speak every clause of the given ``{script, scene}`` segments; returns the clauses per scene name."""
    root = _runtime.teaching_root(Path(__file__))
    seen: set[tuple[str, str]] = set()
    spoken: dict[str, list[tuple[str, Path | None, float]]] = {}
    beats: dict[Path, list] = {}
    for position, segment in enumerate(segments, 1):
        key = (segment["script"], segment["scene"])
        if key in seen:
            continue
        seen.add(key)
        script = root / segment["script"]
        try:
            narration = _runtime.narration_rows(script, segment["scene"])
        except (SyntaxError, StopIteration, FileNotFoundError, ImportError, AttributeError):
            continue
        number = re.match(r"Beat(\d+)", segment["scene"])
        owner = f"beat_{number.group(1)}" if number else segment["scene"]
        speech_root = _runtime.source_speech_root(script, language=language)
        print(f"[speech] {position}/{len(segments)} {segment['scene']} ({language})", flush=True)
        clauses = _speech.synthesize_clause_audio(narration, speech_root / f"{owner}_clauses", language=language)
        missing = [section for (section, text_en, text_de), (_, path, _) in zip(narration, clauses) if (text_en if language == "en" else text_de).strip() and path is None]
        if missing:
            raise RuntimeError(f"No recording for {segment['scene']} clauses {missing}")
        spoken[segment["scene"]] = clauses
        beats.setdefault(speech_root, []).append((segment["scene"], clauses))
    for speech_root, rows in beats.items():
        _speech.write_vo_timing_manifest(rows, speech_root / "timing.json")
    return spoken


def fit_to_windows(segments: list[dict], *, language: str, trace_root: Path, margin: float = 0.05, limit: float = 1.5) -> list[tuple[str, str, float, float]]:
    """⏩ Speed up every recording that runs past the window its subtitle clause was measured to have (from the last render's trace), so the renderer can bind it; returns (clause key, scene, old seconds, new seconds).

    Raises ``RuntimeError`` when a clause would need more than ``limit`` times the speed: shorten that clause instead.
    """
    root = _runtime.teaching_root(Path(__file__))
    changed: list[tuple[str, str, float, float]] = []
    for segment in segments:
        trace = _runtime.source_trace_path(segment, Path(trace_root))
        if not trace.is_file():
            continue
        marks = json.loads(trace.read_text(encoding="utf-8"))["beats"].get(segment["scene"], {})
        script = root / segment["script"]
        narration = _runtime.narration_rows(script, segment["scene"])
        number = re.match(r"Beat(\d+)", segment["scene"])
        directory = _runtime.source_speech_root(script, language=language) / f"{f'beat_{number.group(1)}' if number else segment['scene']}_clauses"
        for index, row in enumerate(narration):
            path, mark = directory / f"clause_{index:02d}.wav", marks.get(row[0])
            if not path.is_file() or mark is None:
                continue
            seconds, window = _speech.probe_duration(path), float(mark["window"])
            if seconds <= window + 0.02:
                continue
            factor = seconds / max(window - margin, 0.1)
            if factor > limit:
                raise RuntimeError(f"{segment['scene']} clause {row[0]!r}: speech {seconds:.1f}s needs {factor:.2f}x to fit {window:.1f}s; shorten the clause")
            temporary = path.with_suffix(".fit.wav")
            _runtime.run_command([*_runtime.ffmpeg_command(), "-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i", str(path), "-filter:a", f"atempo={factor:.4f}", str(temporary)])
            temporary.replace(path)
            changed.append((row[0], segment["scene"], seconds, _speech.probe_duration(path)))
    return changed


def main(argv: list[str] | None = None) -> int:
    """🎬 Synthesize the clause recordings of the selected videos."""
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    videos = _runtime.load_manifest(source_ids=[])
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", choices=("en", "de"), required=True, help="Explicit spoken and caption language")
    parser.add_argument("--video", action="append", choices=[video["id"] for video in videos], help="Video to speak; omitted speaks every lesson")
    parser.add_argument("--output-root", type=Path)
    parser.add_argument("--fit", type=Path, metavar="TRACE_ROOT", help="Instead of speaking, speed up recordings that overrun the clause windows measured by the last render: TRACE_ROOT is <output-root>/<profile>/<language>/<audience>")
    args = parser.parse_args(argv)
    if args.output_root:
        os.environ["SEMIO_TEACHING_OUTPUT_ROOT"] = str(args.output_root.resolve())
    try:
        selected = [video for video in videos if not args.video or video["id"] in args.video]
        segments = [segment for video in selected for chapter in video["chapters"] for segment in chapter["segments"]]
        if args.fit:
            for key, scene, before, after in fit_to_windows(segments, language=args.language, trace_root=args.fit):
                print(f"[speech] {scene} {key}: {before:.2f}s -> {after:.2f}s", flush=True)
            return 0
        _speech.require_backend(args.language)
        spoken = synthesize_segments(segments, language=args.language)
    except _speech.SpeechUnavailable as error:
        print(str(error), file=sys.stderr, flush=True)
        return 3
    except KeyboardInterrupt:
        print("Speech cancelled; finished recordings are reused next time.", flush=True)
        return 130
    except (RuntimeError, ValueError) as error:
        print(str(error), file=sys.stderr, flush=True)
        return 1
    print(f"[speech] {sum(1 for clauses in spoken.values() for _, path, _ in clauses if path)} recordings for {len(spoken)} scenes", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
