import json
import re
import sys
with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
print(json.dumps({row["id"]: bool(re.fullmatch("[a-f0-9]{32}", row["request"])) and row["request"] == row["reply"] and row["status"] == 0 for row in fixture["cases"]}, separators=(",", ":")))
