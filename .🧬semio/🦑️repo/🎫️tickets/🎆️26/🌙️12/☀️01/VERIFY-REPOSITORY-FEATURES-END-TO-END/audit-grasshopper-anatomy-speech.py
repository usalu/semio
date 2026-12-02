import ast
import json
from pathlib import Path
import sys
import wave


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
source = root / "🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🦴️anatomy/🐍️.py"
tree = ast.parse(source.read_text(encoding="utf-8"))
beat = next(node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == "Beat1_Anatomy")
narration = next(
    node.value for node in beat.body
    if isinstance(node, ast.Assign) and any(isinstance(target, ast.Name) and target.id == "NARRATION" for target in node.targets)
)
keys = [section for section, _, _ in ast.literal_eval(narration.args[0])]
speech_root = Path(sys.argv[1])
manifests = list(speech_root.glob("*/timing.json"))
assert len(manifests) == 1
manifest = manifests[0]
payload = json.loads(manifest.read_text(encoding="utf-8"))
measured = payload["beats"][beat.name]
assert payload["source"] == "subtitle"
assert list(measured) == keys
recordings = sorted((manifest.parent / "beat_1_clauses").glob("clause_*.wav"))
assert [recording.name for recording in recordings] == [f"clause_{index:02d}.wav" for index in range(len(keys))]
durations = []
for key, recording in zip(keys, recordings, strict=True):
    with wave.open(str(recording), "rb") as track:
        frames = track.getnframes()
        rate = track.getframerate()
        duration = frames / rate
        audio = track.readframes(frames)
        assert len(audio) == frames * track.getnchannels() * track.getsampwidth()
        assert duration > 0 and any(audio)
        assert abs(measured[key] - duration) <= 0.00051, (key, measured[key], duration)
        durations.append(duration)
print(f"Verified {len(recordings)} authored clauses for {speech_root.name}, {sum(durations):.3f}s of PCM audio, and every timing value")
