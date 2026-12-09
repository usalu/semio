"""🐍️ Independent oracle of the slice log: the files kept after each start are the newest `keep` names in lexical order, and every chunk is appended in order."""
import json, os
v = json.load(open(os.path.join(os.path.dirname(__file__), "🔣️.json"), encoding="utf8"))
names = []
for start in v["starts"]:
    names = sorted(names)[max(0, len(names) - v["keep"] + 1):]
    names.append("%015d-%d.log" % (start, 100 + start))
print(json.dumps({"names": sorted(names), "text": "".join(v["chunks"])}))
