"""⌨️ Check the neutral paging vectors with independent ordered-set and key laws."""
from pathlib import Path
import json
import sys

def main():
    source = Path(sys.argv[1])
    cases = json.loads(source.read_text())["pageCases"]
    for case in cases:
        known = set()
        index = 0
        following = False
        for position, step in enumerate(case["steps"]):
            before = sorted(known)
            identity = before[index] if before else None
            known.update(step["page"])
            rows = sorted(known)
            if following:
                index = len(rows) - 1
            elif identity is not None:
                index = rows.index(identity)
            following &= step["more"]
            if position == 0:
                for key in case["keys"]:
                    if key == "end":
                        index, following = len(rows) - 1, step["more"]
                    elif key == "up":
                        index, following = max(0, index - 1), False
                    elif key in ("filter", "escape", "disconnect"):
                        following = False
                    else:
                        raise ValueError(f"Unknown key {key}")
            assert rows[index] == step["end"], (case["name"], position, rows[index], step["end"])
    print(f"{len(cases)} independent paging vectors passed")

if __name__ == "__main__":
    main()
