import json
import sys

out = []
for case in json.load(sys.stdin)["decisions"]:
    link, partition = case["link"], case["partition"]
    if link in ("correct", "foreign"):
        out.append("keep")
    else:
        out.append("relink" if partition == "ready" else "install")
print(json.dumps(out))
