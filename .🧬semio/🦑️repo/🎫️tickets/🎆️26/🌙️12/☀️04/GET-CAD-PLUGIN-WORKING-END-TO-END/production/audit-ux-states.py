#!/usr/bin/env python3
"""🧭 Read-only scan of the CAD interaction specs: machine states that show no preview, no visual cue or no prompt.
Prints one line per state: NO-DISPLAY (no display entry), NO-VISUAL (no preview, cursor, anchor, snap or visual item),
NO-PROMPT (no prompt label). Idle and committed states are expected to lack a display."""
import json
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[8]
SPECS = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"
VISUAL_ROLES = {"preview", "cursor", "anchor", "snap"}
VISUAL_KINDS = {"point", "snap", "line", "polyline", "curve", "box-preview"}


def is_visual(item):
    kind = item.get("kind") or ""
    return kind.endswith("preview") or kind in VISUAL_KINDS or item.get("role") in VISUAL_ROLES


def main():
    if not SPECS.exists():
        print(f"specs not found under {ROOT}", file=sys.stderr)
        return 1
    rows = []
    for path in sorted(SPECS.glob("*/🕹️interactions/*.json")):
        spec = json.loads(path.read_text(encoding="utf-8"))
        display = {state["state"]: state["items"] for state in spec.get("display", {}).get("states", [])}
        for state in spec["machine"]["states"]:
            name = state["name"]
            items = display.get(name)
            if items is None:
                rows.append(("NO-DISPLAY", path.name, name))
                continue
            if not any(item.get("role") == "prompt" for item in items):
                rows.append(("NO-PROMPT", path.name, name))
            if not any(is_visual(item) for item in items):
                rows.append(("NO-VISUAL", path.name, name))
    print("counts:", dict(Counter(row[0] for row in rows)))
    for kind, file_name, state in rows:
        print(f"{kind}\t{file_name}\t{state}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
