"""🎙️ Lay a local German voice (Piper) on one finished scene: every subtitle clause starts when its subtitle appears in the recorded trace.

Usage: voice_sample.py <clip module> <scene class> <trace.json> <scene.mp4> <piper binary> <model.onnx> <work directory> <output.mp4>
https://github.com/OHF-Voice/piper1-gpl
"""
import importlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
UNITS = {"kWh": "Kilowattstunden", "Wh": "Wattstunden", "kW": "Kilowatt", "MW": "Megawatt", "GW": "Gigawatt", "TW": "Terawatt", "W": "Watt", "kJ": "Kilojoule", "J": "Joule",
         "kg": "Kilogramm", "K": "Kelvin", "°C": "Grad Celsius", "%": "Prozent", "h": "Stunden", "s": "Sekunden", "min": "Minuten", "m²": "Quadratmeter", "m³": "Kubikmeter", "m": "Meter", "cm": "Zentimeter"}
LEAD = 0.25


def spoken(text: str) -> str:
    """🗣️ Write numbers, units and signs the way a German lecturer says them."""
    text = re.sub(r"(?<=\d)[  ](?=\d{3}\b)", "", text)
    text = re.sub(r"\b1 kWh\b", "eine Kilowattstunde", text)
    text = re.sub(r"\b1 (Watt|Kilowatt|Joule)\b", r"ein \1", text)
    for unit in sorted(UNITS, key=len, reverse=True):
        text = re.sub(rf"(?<=\d)[  ]?{re.escape(unit)}(?![\w²³])", f" {UNITS[unit]}", text)
        if len(unit) > 1 or unit == "W":
            text = re.sub(rf"(?<![\w]){re.escape(unit)}(?![\w²³])", UNITS[unit], text)
    text = text.replace("Q-Punkt H", "Q Punkt Ha").replace(" Q h ", " Q Ha ")
    text = re.sub(r"\bKilo = ", "Kilo, das sind ", text)
    text = re.sub(r"\b(Mega|Giga|Tera) = ", r"\1, ", text)
    text = text.replace(" = ", " ist ").replace(" — ", ", ").replace("Leistung-Zeit-Diagramm", "Leistungs-Zeit-Diagramm")
    return re.sub(r"\s+", " ", text).strip()


def main() -> None:
    module, scene, trace, video, piper, model, work, output = sys.argv[1:]
    speech = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🐍️")
    narration = getattr(importlib.import_module(module), scene).NARRATION
    marks = json.loads(Path(trace).read_text(encoding="utf-8"))["beats"][scene]
    work = Path(work)
    work.mkdir(parents=True, exist_ok=True)
    placements, report = [], []
    for index, ((key, _, _), text) in enumerate(zip(narration, speech.subtitle_clauses(narration, source=scene))):
        if not text:
            continue
        audio = work / f"clause_{index:02d}.wav"
        subprocess.run([piper, "-m", model, "-f", str(audio), "--length-scale", "1.04", "--sentence-silence", "0.25"], input=spoken(text), text=True, check=True, capture_output=True)
        start, window = marks[key]["start"], marks[key]["window"]
        seconds = speech.probe_duration(audio)
        placements.append((audio, start + LEAD))
        report.append((key, start, window, round(seconds, 2), round(window - LEAD - seconds, 2), spoken(text)))
    for row in report:
        print(*row, sep=" | ")
    track = speech.assemble_aligned_track(placements, work / "track.mp3", total_duration=speech.probe_duration(Path(video)))
    subprocess.run([*speech.ffmpeg_command(), "-y", "-v", "error", "-i", video, "-i", str(track), "-map", "0:v", "-map", "1:a", "-c:v", "copy",
                    "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-movflags", "+faststart", output], check=True)
    print("tightest clause margin", min(row[4] for row in report), "s; video", speech.probe_duration(Path(video)), "s")


if __name__ == "__main__":
    main()
