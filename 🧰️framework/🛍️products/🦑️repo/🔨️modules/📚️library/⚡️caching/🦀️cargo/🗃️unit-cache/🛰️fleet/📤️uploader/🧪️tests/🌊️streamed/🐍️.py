"""🐍️ Independent oracle of the upload residency rule: reads the fixture (argv[1]) and prints, per case, the output names the uploader streams from disk and the ones it may hold in memory, sorted. It shares no code with the TypeScript uploader."""
import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps([
    {
        "streamed": sorted(row["name"] for row in case["outputs"] if row["kind"] == "binary"),
        "resident": sorted(row["name"] for row in case["outputs"] if row["kind"] != "binary"),
    }
    for case in fixture["cases"]
]))
