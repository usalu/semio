#!/usr/bin/env python3
"""Language-agnostic oracle for the wfc2d fill tick payload vector."""

from __future__ import annotations

import json
import sys
from pathlib import Path

FIXTURE = (
    Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
    / "✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json"
)


def validate(payload: dict) -> None:
    assert isinstance(payload, dict)
    assert set(payload) >= {"assignments", "contradiction", "done"}
    assert isinstance(payload["assignments"], dict)
    assert isinstance(payload["contradiction"], bool)
    assert isinstance(payload["done"], bool)
    decided = sum(1 for value in payload["assignments"].values() if value is not None)
    assert decided == 2
    assert payload["assignments"]["room-a"] == "room"
    assert payload["assignments"]["corridor"] is None
    assert payload["assignments"]["room-b"] == "room"
    assert payload["contradiction"] is False
    assert payload["done"] is False


def main() -> int:
    path = next((parent / FIXTURE for parent in Path(__file__).resolve().parents
                 if (parent / FIXTURE).is_file()), None)
    if path is None:
        raise FileNotFoundError(FIXTURE)
    payload = json.loads(path.read_text())
    validate(payload)
    print("ok", path)
    return 0


if __name__ == "__main__":
    sys.exit(main())
