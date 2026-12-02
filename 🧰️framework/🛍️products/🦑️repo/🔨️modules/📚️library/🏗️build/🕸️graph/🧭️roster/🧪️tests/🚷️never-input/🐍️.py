"""Independent oracle of the never-input paths: `python3 -I 🐍️.py <roster schema.json> <workspace>` walks <workspace> with the declared rule "a directory whose name is listed under directoryNames or starts with a directoryPrefix is never entered" and prints {"members":[sorted relative file paths of the walk]}. Standard library only."""
import json
import os
import sys

declared = json.load(open(sys.argv[1], encoding="utf8"))["$defs"]["NeverInput"]["const"]
root = sys.argv[2]


def never(name):
    return name in declared["directoryNames"] or any(name.startswith(prefix) for prefix in declared["directoryPrefixes"])


members = []
for current, directories, files in os.walk(root):
    directories[:] = [name for name in directories if not never(name) and name != ".🧬semio" and not os.path.islink(os.path.join(current, name))]
    for name in files:
        members.append(os.path.relpath(os.path.join(current, name), root).replace(os.sep, "/"))
print(json.dumps({"members": sorted(members)}, ensure_ascii=False))
