"""Independent oracle of the sandbox process selection: a process belongs to a sandbox when its command line names a path below one of the sandbox folders."""
import json, sys
def belongs(command, roots):
    text = command.replace("\\", "/")
    return any(root.replace("\\", "/") + "/" in text for root in roots)
data = json.load(sys.stdin)
print(json.dumps([[pid for pid, command in c["rows"] if pid != c.get("self") and belongs(command, c["roots"])] for c in data["cases"]]))
