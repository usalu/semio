"""🪞️ Independent accounting oracle for the shared grant identity cases."""
import json
from pathlib import Path


def owner(row):
    boot, pid, start = (row.get(key) for key in ("bootAtMs", "pid", "startMs"))
    if all(isinstance(value, int) for value in (boot, pid, start)) and boot >= 0 and pid > 0 and start > 0:
        return boot, pid, start
    return None


def charged(rows):
    explicit = {owner(row) for row in rows if row["operation"] != "unadmitted-run" and "lentSinceMs" not in row and "foreign" not in row and owner(row) is not None}
    return [row["id"] for row in rows if row["operation"] != "unadmitted-run" or "foreign" in row or owner(row) not in explicit]


def main():
    cases = json.loads(Path(__file__).with_name("accounted-grants.json").read_text(encoding="utf-8"))
    for case in cases:
        assert charged(case["grants"]) == case["expected"], case["id"]
    print(f"{len(cases)} accounting cases passed")


if __name__ == "__main__":
    main()
