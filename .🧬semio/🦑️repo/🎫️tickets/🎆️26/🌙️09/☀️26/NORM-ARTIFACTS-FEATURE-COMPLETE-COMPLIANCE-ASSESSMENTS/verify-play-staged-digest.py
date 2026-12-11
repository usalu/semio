from hashlib import sha256
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("play-staged-digest.json").read_text(encoding="utf-8"))


def digest(files):
    state = sha256()
    for name in sorted(files, key=lambda value: value.encode("utf-16-be")):
        content = files[name].encode("utf-8")
        header = json.dumps([name, len(content)], ensure_ascii=False, separators=(",", ":"))
        state.update((header + "\n").encode("utf-8"))
        state.update(content)
    return state.hexdigest()


component = digest(fixture["componentFiles"])
for row in fixture["cases"]:
    support = digest({**fixture["sharedFiles"], fixture["fontName"]: row["fontContents"]})
    assert sha256((support + component).encode("ascii")).hexdigest() == row["expectedSha256"]
print(f"Python hashlib agrees on {len(fixture['cases'])} staged Play receipt digests.")
