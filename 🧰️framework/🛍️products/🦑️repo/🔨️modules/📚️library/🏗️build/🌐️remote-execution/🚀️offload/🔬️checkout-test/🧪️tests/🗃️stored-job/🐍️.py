"""🗃️ Independent Python oracle of `🔣️.json`: every job of a worker runs on stored tools for the folder it runs in (a gate its overlay, a test file the checkout), and none starts a reinstall. Usage: python3 -I 🐍️.py"""
import json,os
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
GATES=("typecheck","tests","cargo")
print(json.dumps([["folder" if row["job"] in GATES else "checkout","off"] for row in F["jobs"]]))
