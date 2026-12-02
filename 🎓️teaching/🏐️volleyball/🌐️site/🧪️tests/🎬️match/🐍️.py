"""🐍️ Oracle of the match fold: scoring, side-out, rotation and who serves, computed independently with numpy and written to 🧫️fixtures/🔣️.json.

The line-up of the 5-1 is an array of the roles in zones 1 to 6; a side-out moves every player one zone clockwise, which is a roll of that array by one. The rotation of the 5-1 is named by the zone of the setter (S1 to S6). The beach pair has no zones: the server alternates after a side-out.
Rules: the serving team scores on winning its serve and keeps the serve; the receiving team that wins the rally scores, gets the serve and rotates; a serving team that loses the rally only hands the serve over.
Run: python 🐍️.py
"""
import json
import pathlib

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
CATALOG = HERE.parents[2] / "🗂️catalog" / "🔄️systems"
ORDER = json.loads((CATALOG / "5-1" / "🔣️.json").read_text(encoding="utf-8"))["system"]["zoneOrder"]


def lineup(rotation: int) -> np.ndarray:
    return np.array([ORDER[(zone - rotation) % 6] for zone in range(1, 7)])


def setter_rotation(zones: np.ndarray) -> int:
    return int(np.where(zones == "S")[0][0]) + 1


def play(discipline: str, rotation: int, serving: bool, winners: list[str]) -> list[dict]:
    zones = lineup(rotation) if discipline == "indoor" else None
    us = them = 0
    out = []
    for winner in winners:
        if winner == "us":
            us += 1
        else:
            them += 1
        if winner == "us" and not serving:
            serving = True
            if zones is not None:
                zones = np.roll(zones, -1)
                rotation = setter_rotation(zones)
            else:
                rotation = 3 - rotation
        elif winner == "them" and serving:
            serving = False
        out.append({"us": us, "them": them, "rotation": rotation, "serving": serving})
    return out


def main() -> None:
    rng = np.random.default_rng(20261130)
    cases = []
    for discipline, rotations in (("indoor", range(1, 7)), ("beach", range(1, 3))):
        for rotation in rotations:
            for serving in (False, True):
                winners = ["us" if bit else "them" for bit in rng.integers(0, 2, size=20)]
                cases.append({"id": f"{discipline}-r{rotation}-{'serve' if serving else 'receive'}", "setup": {"discipline": discipline, "rotation": rotation, "serving": serving}, "winners": winners, "after": play(discipline, rotation, serving, winners)})
    side_out = [play("indoor", k, False, ["us"])[0]["rotation"] for k in range(1, 7)]
    assert side_out == [6, 1, 2, 3, 4, 5], side_out
    (HERE / "🧫️fixtures").mkdir(exist_ok=True)
    (HERE / "🧫️fixtures" / "🔣️.json").write_text(json.dumps({"schema": "semio.volleyball.site.match-oracle/v1", "oracle": f"numpy {np.__version__}", "sideOutFromS1ToS6": side_out, "cases": cases}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"{len(cases)} cases, numpy {np.__version__}")


if __name__ == "__main__":
    main()
