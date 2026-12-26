import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
for line in path.read_text().splitlines():
    if not line.startswith("{"):
        continue
    try:
        row = json.loads(line)
    except json.JSONDecodeError:
        continue
    if "route" not in row:
        continue
    print(json.dumps({
        "route": row["route"],
        "pointerError": row.get("pickerPointerError"),
        "armInput": row.get("afterArm", {}).get("input"),
        "armStep": row.get("afterArm", {}).get("step"),
        "typeInput": row.get("afterType", {}).get("input"),
        "enterInput": row.get("afterEnter", {}).get("input"),
        "enterStep": row.get("afterEnter", {}).get("step"),
        "choices": row.get("afterArm", {}).get("choices", []),
        "newObjectCount": len(row.get("newObjects", [])),
        "inputEvents": [{key: event.get(key) for key in ("kind", "key", "target", "slot", "defaultPrevented")} for event in row.get("inputEvents", []) if event.get("key") in ("d", "2", ".", "7", "5", "Enter")],
        "logs": row.get("logs", []),
    }))
