import json
import re
import sys
import tomllib
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text())
latest = {}
for row in cases["records"]:
    match = re.fullmatch(r"(\d{13})-\d{6}-(.+)", row["hlc"])
    if match is None or match[2] != cases["origin"]:
        continue
    at = int(match[1])
    path = row["path"]
    parts = path.split("/")
    if not cases["now"] - 180_000 <= at <= cases["now"] + 5_000 or row["hlc"] > cases["head"]:
        continue
    if row["reassert"] if "reassert" in row else False:
        continue
    if any(part in {"", ".", ".."} for part in parts):
        continue
    value = [row["hlc"], row["operation"] in {"put", "link"}, at]
    if path not in latest or value[0] > latest[path][0]:
        latest[path] = value
assert latest == cases["expected"]
for case in cases["cargo"]:
    assert tomllib.loads(case["toml"]).get("package", {}).get("name") == case["name"]
print("Independent Python JSON and TOML readers agree with the project evidence vectors.")
