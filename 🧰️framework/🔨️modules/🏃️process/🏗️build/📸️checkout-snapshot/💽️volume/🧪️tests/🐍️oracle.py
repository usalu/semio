import hashlib
import json
import os
import subprocess
import sys

"""🐍️ Independent oracle of the overlay volume: reads the policy JSON itself and judges the next step, the command sequence, the marker files, the tree digest and the placement of a real mounted volume without any code of the module."""

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = json.load(open(os.path.join(HERE, "..", "🔣️.json")))


def next_step(platform, image, mounted, marked):
    if platform not in POLICY["platforms"]:
        return "none"
    if not image:
        return "create"
    if not mounted:
        return "attach"
    return "ready" if marked else "mark"


def sequence(image, persisted):
    commands, mounted, marked = [], False, False
    while True:
        step = next_step("darwin", image, mounted, marked)
        if step == "ready":
            return commands
        if step == "create":
            commands.append("create")
            image = True
        elif step == "attach":
            commands.append("attach")
            mounted, marked = True, persisted
        else:
            commands += ["detach", "attach"]
            marked = True
            persisted = True


def digest(directory):
    rows = []
    for base, names, files in os.walk(directory):
        names.sort()
        for name in sorted(files):
            path = os.path.join(base, name)
            rows.append(os.path.relpath(path, directory) + "\t" + hashlib.sha256(open(path, "rb").read()).hexdigest())
    return hashlib.sha256("\n".join(rows).encode()).hexdigest()


def marked(mount):
    out = {}
    for marker in POLICY["markers"]:
        path = os.path.join(mount, marker["path"])
        out[marker["path"]] = os.path.isfile(path) and open(path).read() == marker["text"]
    return out


def placement(mount, home):
    listing = subprocess.run(["mount"], capture_output=True, text=True).stdout
    row = [line for line in listing.splitlines() if " on " + os.path.realpath(mount) + " (" in line]
    status = subprocess.run(["mdutil", "-s", mount], capture_output=True, text=True).stdout
    return {
        "otherDevice": os.stat(mount).st_dev != os.stat(home).st_dev,
        "mounted": len(row) == 1,
        "nobrowse": len(row) == 1 and "nobrowse" in row[0],
        "apfs": len(row) == 1 and "apfs" in row[0],
        "spotlightOff": "disabled" in status.lower(),
    }


def base_name(root, chosen):
    return hashlib.sha256((root if chosen is None else chosen + "\n" + root).encode()).hexdigest()[:4]


command = sys.argv[1]
if command == "plan":
    print(json.dumps([{"platform": p, "image": i, "mounted": m, "marked": k, "next": next_step(p, i, m, k)} for p in ("darwin", "linux", "win32") for i in (False, True) for m in (False, True) for k in (False, True)]))
elif command == "sequence":
    print(json.dumps([{"image": i, "persisted": p, "commands": sequence(i, p)} for i, p in ((False, False), (True, False), (True, True))]))
elif command == "digest":
    print(digest(sys.argv[2]))
elif command == "marked":
    print(json.dumps(marked(sys.argv[2])))
elif command == "placement":
    print(json.dumps(placement(sys.argv[2], sys.argv[3])))
elif command == "base":
    print(base_name(sys.argv[2], None if sys.argv[3] == "-" else sys.argv[3]))
