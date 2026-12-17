import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
margin = max(fixture["marginMinimum"], fixture["grant"] * fixture["marginBasisPoints"] // 10000)
print(json.dumps([row["megabytes"] - fixture["grant"] >= margin for row in fixture["cases"]]))
