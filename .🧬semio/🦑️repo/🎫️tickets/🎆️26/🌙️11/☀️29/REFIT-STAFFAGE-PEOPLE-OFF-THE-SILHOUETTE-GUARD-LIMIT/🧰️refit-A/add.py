"""➕️ Appends hand-written ops to the ops of a person: add.py <id> '<json list of ops>' (before the notes)."""
import json, os, sys
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "ops", f"{sys.argv[1]}.json")
ops = json.load(open(path)) if os.path.exists(path) else []
ops = [o for o in ops if o["op"] != "note"] + json.loads(sys.argv[2]) + [o for o in ops if o["op"] == "note"]
open(path, "w").write("[\n" + ",\n".join("  " + json.dumps(o, ensure_ascii=False) for o in ops) + "\n]\n")
print(len(ops), "ops")
