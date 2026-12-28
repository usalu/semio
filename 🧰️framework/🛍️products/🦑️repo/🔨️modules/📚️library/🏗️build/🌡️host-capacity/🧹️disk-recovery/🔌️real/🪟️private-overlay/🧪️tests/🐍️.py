"""Independent oracle of the dead private overlay rule: a directory of the private name goes when nobody owns it, nothing has it open and its lease can be taken."""
import json, re, sys
data = json.load(sys.stdin)
print(json.dumps([bool(c["directory"] and re.fullmatch(r"o-[0-9a-f]{12}", c["entry"]) and not c["owned"] and not c["open"] and c["claimed"]) for c in data["cases"]]))
