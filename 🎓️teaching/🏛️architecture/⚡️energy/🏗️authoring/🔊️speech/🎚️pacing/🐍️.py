"""🎚️ Speak the clauses of scenes and report in seconds, without drawing a frame, how speech, subtitles and picture fit together.

Usage: 🐍️.py <clip 🐍️.py> [scene …] [--silent]

Every clause is recorded into the renderer's speech store, the measured lengths go to ``timing.json``, the clip loads them
again as in a render, then each scene is run with skipped animations; a subtitle of more than two lines stops the run. ``action`` is the time the picture moves before the subtitle only waits, ``pause`` the silence before the clause.
"""

from __future__ import annotations

import argparse
import importlib
import os
import re
import sys
from pathlib import Path

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))
AUTHORING = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring"
LANGUAGE = "de"
LONGEST_PAUSE = 1.6


def pacing(rows: list[tuple[str, float]], marks: dict[str, dict[str, float]]) -> list[dict]:
    """⏱️ Start, speech length, preceding silence and picture time of every clause on the video's clock."""
    report, end = [], 0.0
    for key, seconds in rows:
        mark = marks.get(key)
        if mark is None:
            report.append({"key": key, "problem": "never shown"})
            continue
        entry = {"key": key, "start": mark["start"], "speech": seconds, "pause": mark["start"] - end, "action": mark.get("action", 0.0)}
        if seconds > mark["window"] + 0.02:
            entry["problem"] = "speech longer than its subtitle"
        elif report and entry["pause"] > LONGEST_PAUSE:
            entry["problem"] = "long pause before"
        report.append(entry)
        end = mark["start"] + seconds
    return report


def unloaded(rows: dict[str, list[tuple[str, float]]], timing: dict[str, dict[str, float]]) -> list[str]:
    """🔌 Scenes whose measured clause lengths the clip did not load by itself, as the renderer needs it to."""
    return [name for name, clauses in rows.items()
            if any(abs(timing.get(name, {}).get(key, -1.0) - seconds) > 0.01 for key, seconds in clauses)]


def _scenes(module, names: list[str]) -> list:
    return [scene for name, scene in vars(module).items() if isinstance(scene, type) and scene.__module__ == module.__name__ and hasattr(scene, "NARRATION")
            and (not names or name in names)]


def _record(speech, store: Path, scenes: list) -> dict[str, list[tuple[str, float]]]:
    rows = {}
    for scene in scenes:
        number = re.match(r"Beat(\d+)", scene.__name__)
        owner = f"beat_{number.group(1)}" if number else scene.__name__
        rows[scene.__name__] = speech.synthesize_clause_audio(scene.NARRATION, store / f"{owner}_clauses")
        missing = [key for (key, _, german), (_, path, _) in zip(scene.NARRATION, rows[scene.__name__]) if german.strip() and path is None]
        if missing:
            raise SystemExit(f"{scene.__name__}: no recording for {', '.join(missing)}")
    for backend in speech.resolve_backends():
        getattr(backend, "close", lambda: None)()
    speech.write_vo_timing_manifest(list(rows.items()), store / "timing.json")
    return {name: [(key, seconds) for key, path, seconds in clauses if path] for name, clauses in rows.items()}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip", type=Path)
    parser.add_argument("scenes", nargs="*")
    parser.add_argument("--silent", action="store_true", help="only list problems and totals")
    args = parser.parse_args()
    script = args.clip.resolve()
    os.environ.update(SEMIO_TEACHING_LANGUAGE=LANGUAGE, SEMIO_TEACHING_PROFILE="preview", VO_TRACE="1")
    speech = importlib.import_module(f"{AUTHORING}.🔊️speech.🐍️")
    runtime = importlib.import_module(f"{AUTHORING}.🎬️clip.⚙️runtime.🐍️")
    visuals = importlib.import_module(f"{AUTHORING}.🎨️visuals.🐍️")
    store = runtime.source_speech_root(script, language=LANGUAGE)
    os.environ["SEMIO_TEACHING_SPEECH_ROOT"] = str(store.parent)
    module = importlib.import_module(".".join(script.relative_to(ROOT).with_suffix("").parts))
    scenes = _scenes(module, args.scenes)
    if not scenes:
        raise SystemExit("no matching scene")
    rows = _record(speech, store, scenes)
    visuals._VO_TIMING.clear()
    scenes = _scenes(importlib.reload(module), args.scenes)
    ignored = unloaded(rows, visuals._VO_TIMING)
    if ignored:
        raise SystemExit(f"{script.parent.name} does not load its timing.json, the render would ignore the voice in {', '.join(ignored)}")
    trace, actions = visuals._trace_clause, {}

    def trace_clause(scene, key, *, start, used, remaining):
        trace(scene, key, start=start, used=used, remaining=remaining)
        actions.setdefault(visuals.vo_beat_id(scene), {}).setdefault(key, used)

    visuals._trace_clause = trace_clause
    from manim import tempconfig

    failed = False
    scratch = str(store.parents[2] / "pacing" / store.name)
    os.environ["SEMIO_TEACHING_OUTPUT_ROOT"] = scratch
    for scene in scenes:
        name = scene.__name__
        with tempconfig({"save_last_frame": True, "pixel_width": 320, "pixel_height": 180, "frame_rate": 15, "media_dir": scratch, "disable_caching": True,
                         "progress_bar": "none", "verbosity": "ERROR"}):
            instance = scene()
            instance.render()
        marks = {key: mark | {"action": actions.get(name, {}).get(key, 0.0)} for key, mark in visuals._VO_TRACE.get(name, {}).items()}
        report, length = pacing(rows[name], marks), float(instance.renderer.time)
        spoken = sum(seconds for _, seconds in rows[name])
        print(f"\n{name}: {length:.0f} s, spoken {spoken / length:.0%}")
        for entry in report:
            problem = entry.get("problem", "")
            failed |= bool(problem)
            if "start" in entry and (problem or not args.silent):
                print(f"  {entry['key']:22s} start {entry['start']:6.1f}  speech {entry['speech']:5.1f}  action {entry['action']:5.1f}  pause {entry['pause']:4.1f}  {'! ' + problem if problem else ''}")
            elif "start" not in entry:
                print(f"  {entry['key']:22s} ! {problem}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
