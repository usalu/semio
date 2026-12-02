"""🎬 Join the measured narration to the completed scene through the production media function."""

import importlib
import json
from pathlib import Path
import shutil
import sys


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
runtime = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.⚙️runtime.🐍️")
picture, trace, manifest, output = map(Path, sys.argv[1:])
scene = "Beat1_Anatomy"
marks = json.loads(trace.read_text(encoding="utf-8"))["beats"][scene]
authored = json.loads(manifest.read_text(encoding="utf-8"))["beats"][scene]
assert list(marks) == list(authored) and len(authored) == 24
recordings = sorted((manifest.parent / "beat_1_clauses").glob("clause_*.wav"))
assert len(recordings) == len(authored)
runtime.clause_interval(marks, first=next(iter(authored)), last=next(reversed(authored)))
shutil.copyfile(picture, output)
runtime.attach_source_narration(output, list(zip(authored, recordings, strict=True)), marks)
