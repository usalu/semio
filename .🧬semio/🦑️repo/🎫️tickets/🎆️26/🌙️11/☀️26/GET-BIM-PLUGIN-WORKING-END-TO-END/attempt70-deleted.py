"""🗑️ Files deleted by a publication after the cut-off that attempt 70 still had. usage: python3 -I attempt70-deleted.py ROOT OUT.json"""
import importlib.util, json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("plan", HERE / "attempt70-plan.py")
plan = importlib.util.module_from_spec(spec)
spec.loader.exec_module(plan)
frozen, root = plan.frozen, pathlib.Path(sys.argv[1])
deleted = set()
for segment in (frozen.STORE / "origins").glob("*/segments/*.jsonl"):
    for line in segment.read_bytes().splitlines():
        if b'"delete"' in line:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("operation") == "delete" and int(row["hlc"].split("-")[0]) / 1000 >= plan.CUT:
                deleted.add(row["path"])
absent = {path for path in deleted if not (root / path).exists() and not set(path.split("/")) & plan.SKIPPED}
add = {}
for path, rows in frozen.history(absent).items():
    before = [row for row in rows if int(row["hlc"].split("-")[0]) / 1000 < plan.CUT]
    if before and before[-1]["operation"] == "put" and frozen.blob(before[-1]["sha256"]) is not None:
        add[path] = before[-1]["sha256"]
pathlib.Path(sys.argv[2]).write_text(json.dumps(add, ensure_ascii=False, indent=1), encoding="utf-8")
print(f"deleted after the cut {len(deleted)}, absent {len(absent)}, to add back {len(add)}")
for path in sorted(add):
    print("  " + path)
