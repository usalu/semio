"""✅️ Checks the wire-notation fixtures of items 10, 15, 16, 19 and 20 against the JSON mirrors. Run: python3 -I schema-mutations-1223-b-fixtures.py"""
import json
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
source = (HERE / "schema-mirrors-1223-fixtures.py").read_text(encoding="utf-8")
exec(source.split("removed = set()")[0])

PROJECT = {"name": "", "description": "", "author": "", "organization": "", "phase_names": [], "number": "", "client": "", "address": "", "status": "", "issue_date": "", "units": {"length": "Metre", "area": "SquareMetre", "volume": "CubicMetre", "angle": "Degree", "slope": "Percent", "length_precision": 2, "area_precision": 2, "volume_precision": 2, "angle_precision": 2}}
for name in ["10-keynotes", "15-foundations", "16-terrain", "19-scope-view-range", "20-revision-clouds"]:
    fixture = json.loads((HERE / "schema-fixtures-1223" / f"{name}.json").read_text(encoding="utf-8"))
    failures = check({"schema": "bim", **fixture["input"], "project": PROJECT}, snapshot, snapshot)
    operations = 0
    for index, row in enumerate(fixture["steps"]):
        for operation in [row["mutation"], *row.get("inverse", [])]:
            operations += 1
            errors = check(operation, mutations, mutations)
            if row["outcome"] != "rejected":
                failures += [f"step {index} {operation['mutation']} {e}" for e in errors]
        if "diff" in row:
            failures += [f"step {index} diff {e}" for e in check(row["diff"], diff, diff)]
    print(name, f"steps={len(fixture['steps'])} mutations={operations}", "OK" if not failures else failures[:10])
