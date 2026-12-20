"""🚚️ Independent hashlib/pathlib witness of the directory a funded nested cache area lives in: the funded compiler lane below the short root on the platforms it is funded on, the mounted root of its own partition elsewhere."""
import hashlib
import json
import pathlib
import sys

request = json.load(sys.stdin)
rules = request["rules"]
rows = []
for case in request["cases"]:
    if case["platform"] not in rules["platforms"]:
        image = pathlib.PurePosixPath(case["workspace"]) / rules["partitionDirectory"]
    else:
        live = case["live"] if case["live"] and pathlib.PurePosixPath(case["live"]).is_absolute() else None
        digest = hashlib.sha256((live or case["workspace"]).encode("utf-8")).hexdigest()[: rules["shortHashCharacters"]]
        parent = pathlib.PurePosixPath(case["chosen"]) / rules["chosenDirectory"] / digest / rules["parentDirectory"]
        key = hashlib.sha256((rules["childKeyDomain"] + "\0" + str(parent)).encode("utf-8")).hexdigest()[: rules["childKeyCharacters"]]
        image = parent.parent / (parent.name + rules["siblingSeparator"] + key)
    rows.append(str(image / rules["mountDirectory"] / rules["areaDirectory"]))
json.dump(rows, sys.stdout)
