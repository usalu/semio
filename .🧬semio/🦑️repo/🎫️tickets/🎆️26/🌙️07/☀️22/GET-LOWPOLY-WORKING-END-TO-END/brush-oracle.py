"""⌨️ Independent oracle of the brush size keys and the Shift line (NumPy). Run with the repo `.venv` Python."""

import json
import math
from pathlib import Path

import numpy

TARGET = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint/🧪️tests/🧫️fixtures/brush.json"


def stepped(size: float, steps: int) -> int:
    held = int(numpy.clip(math.floor(size + 0.5), 1, 128))
    for _ in range(abs(steps)):
        half_up = lambda value: math.floor(value + 0.5)
        held = max(half_up(held * 1.25), held + 1) if steps > 0 else min(half_up(held / 1.25), held - 1)
        held = int(numpy.clip(held, 1, 128))
    return held


def line(start: list, end: list) -> list:
    steps = max(1, math.ceil(float(numpy.hypot(end[0] - start[0], end[1] - start[1])) / 0.2 - 1e-6))
    return numpy.linspace(start, end, steps + 1).tolist()


def main() -> None:
    sizes = [{"size": size, "steps": steps, "expected": stepped(size, steps)} for size, steps in [(16, 1), (16, -1), (1, -1), (1, 1), (2, 1), (128, 1), (100, 3), (16, 0), (3, -2), (0.5, 1)]]
    lines = [{"from": start, "to": end, "expected": line(start, end)} for start, end in [([0.1, 0.1], [0.9, 0.1]), ([0.2, 0.8], [0.25, 0.8]), ([0.0, 0.0], [1.0, 1.0]), ([0.5, 0.5], [0.5, 0.5])]]
    TARGET.write_text(json.dumps({"version": 1, "sizes": sizes, "lines": lines}, indent=1) + "\n")


if __name__ == "__main__":
    main()
