"""📌️ Independent model of the Node.js pin check: reads `engines.node` of the root package.json and every Node.js asset of the bootstrap pins, and prints the sorted distinct versions of both, so a pin that differs from the engines is visible as two different lines.
@see ../../🧬️schema/🔣️.json
@see ../../🐚️.sh
"""
import json,sys
engines=json.load(open(sys.argv[1],encoding="utf-8"))["engines"]["node"]
assets=json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["Pins"]["const"]["assets"]
print(json.dumps({"engines":engines,"pins":sorted({row["version"] for row in assets if row["tool"]=="node"}),"platforms":sorted(f'{row["platform"]}-{row["arch"]}' for row in assets if row["tool"]=="node")}))
