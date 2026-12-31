"""🎙️ Render one scene with a connected narration: the local voice speaks every clause first, the scene then holds exactly as long as the speech, and each clause is laid on its recorded subtitle time.

Usage: voice_flow.py <text.json> <piper binary> <model.onnx> <work directory> <output.mp4> [final|preview]
"""
import importlib
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve()
ROOT = next(path for path in HERE.parents if (path / "🧰️framework").is_dir())
sys.path[:0] = [str(ROOT), str(HERE.parent)]
EARLY, TAIL, FIRST = 0.10, 0.35, 0.70


def main() -> None:
    text_file, piper, model, work, output, *rest = sys.argv[1:]
    work = Path(work)
    work.mkdir(parents=True, exist_ok=True)
    os.environ.update(SEMIO_TEACHING_PROFILE=(rest or ["final"])[0], SEMIO_TEACHING_LANGUAGE="de", SEMIO_TEACHING_OUTPUT_ROOT=str(work / "out"), VO_TRACE="1")
    from voice_sample import spoken

    case = json.loads(Path(text_file).read_text(encoding="utf-8"))
    speech = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🐍️")
    visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
    scene = getattr(importlib.import_module(case["module"]), case["scene"])
    assert [key for key, _, _ in scene.NARRATION] == list(case["de"]), "clause keys differ"
    scene.NARRATION = [(key, english, case["de"][key]) for key, english, _ in scene.NARRATION]

    def say(item):
        index, text = item
        audio = work / f"clause_{index:02d}.wav"
        subprocess.run([piper, "-m", model, "-f", str(audio), "--length-scale", "1.06", "--sentence-silence", "0.3"], input=spoken(text), text=True, check=True, capture_output=True)
        return audio, speech.probe_duration(audio)

    with ThreadPoolExecutor(2) as pool:
        clips = list(pool.map(say, enumerate(speech.subtitle_clauses(scene.NARRATION, source=case["scene"]))))
    seconds = {key: length for (key, _, _), (_, length) in zip(scene.NARRATION, clips)}
    first = scene.NARRATION[0][0]
    visuals._VO_TIMING[case["scene"]] = {key: length + TAIL + case.get("breath", {}).get(key, 0.0) + (FIRST if key == first else -EARLY) for key, length in seconds.items()}
    visuals.narration_seconds = visuals.subtitle_read_seconds = lambda narration, key=None: 0.0

    from manim import tempconfig

    height, width = (1080, 1920) if os.environ["SEMIO_TEACHING_PROFILE"] == "final" else (480, 854)
    with tempconfig({"pixel_width": width, "pixel_height": height, "frame_rate": 30 if height == 1080 else 15, "media_dir": str(work / "m"), "output_file": "scene", "disable_caching": True, "progress_bar": "none", "verbosity": "WARNING"}):
        instance = scene()
        instance.render()
        video = Path(instance.renderer.file_writer.movie_file_path)
    marks = visuals._VO_TRACE[case["scene"]]
    total = speech.probe_duration(video)
    placements = [(audio, FIRST if key == first else marks[key]["start"] - EARLY) for (key, _, _), (audio, _) in zip(scene.NARRATION, clips)]
    end = 0.0
    for (key, _, text), (_, start), (_, length) in zip(scene.NARRATION, placements, clips):
        print(f"{key:8s} start {start:7.2f}  speech {length:5.2f}  pause before {start - end:5.2f}")
        end = start + length
    track = speech.assemble_aligned_track(placements, work / "track.mp3", total_duration=total)
    subprocess.run([*speech.ffmpeg_command(), "-y", "-v", "error", "-i", str(video), "-i", str(track), "-map", "0:v", "-map", "1:a", "-c:v", "copy", "-af", "loudnorm=I=-16:TP=-1.5:LRA=11",
                    "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-movflags", "+faststart", output], check=True)
    print("video", round(total, 2), "s, spoken", round(sum(seconds.values()), 2), "s")


if __name__ == "__main__":
    main()
