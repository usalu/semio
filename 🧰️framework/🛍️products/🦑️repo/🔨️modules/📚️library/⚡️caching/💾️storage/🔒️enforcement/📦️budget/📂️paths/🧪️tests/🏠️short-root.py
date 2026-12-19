"""🏠️ Independent hashlib/pathlib witness of the short root placement of the darwin compiler parent."""
import hashlib
import json
import pathlib
import sys

request = json.load(sys.stdin)
rows = []
for case in request["cases"]:
    live = case["live"] if case["live"] and pathlib.PurePosixPath(case["live"]).is_absolute() else None
    digest = hashlib.sha256((live or case["workspace"]).encode("utf-8")).hexdigest()[: request["hashCharacters"]]
    rows.append(str(pathlib.PurePosixPath(case["home"]) / request["homeDirectory"] / digest / case["directory"]))
json.dump(rows, sys.stdout)
