"""🌒️ Prepared, not applied: faint corners need a contrast above sensor noise, so that near-duplicate noisy photos keep their cameras. Run with --apply."""
import sys
from pathlib import Path

ENGINE = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine"
HUNKS = [
    ("🌟️feature/🔎️detectors/🦀️.rs", "const ORB_FAINT_FAST_THRESHOLD: f32 = 0.02;", "const ORB_FAINT_FAST_THRESHOLD: f32 = 0.04;"),
    ("🌟️feature/🔎️detectors/🦀️.rs", "a quarter of it, still well above the noise of an 8-bit sensor.", "half of it, above the noise of an 8-bit sensor."),
    ("🌟️feature/🧪️tests/🧫️fixtures/🌒️dim-half.json", '"faintThreshold":0.02', '"faintThreshold":0.04'),
    ("🏭️reconstruction/🧪️tests/🧫️fixtures/👯️near-duplicates.json", '"noiseLevels": 3', '"noiseLevels": 6'),
]


def main() -> None:
    apply = "--apply" in sys.argv[1:]
    for root in (Path.home() / ".rb/rc-bdc1", Path.home() / "Documents/semio"):
        for name, old, new in HUNKS:
            path = root / ENGINE / name
            source = path.read_text()
            if new not in source:
                assert source.count(old) == 1, (path, old)
                if apply:
                    path.write_text(source.replace(old, new))
        print(root, "applied" if apply else "applies cleanly")


main()
