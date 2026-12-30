"""🔏️ Says whether the sealed tools of this machine hold live's text of one file, tool by tool. Usage: sealed-has-text.py <repo path> [wait <until HHMM>]. Reads only. Exit 0 when every tool that contains the file has live's text."""
import glob, hashlib, json, os, sys, time
R = os.path.expanduser("~/Documents/semio/"); B = R + ".🧬semio/🦑️repo/⚡️cache/implementation/"; path = sys.argv[1]
def look():
    want = hashlib.sha256(open(R + path, "rb").read()).hexdigest(); new, old = [], []
    for f in glob.glob(B + "*/current.json"):
        try: d = json.load(open(os.path.dirname(f) + "/" + json.load(open(f))["digest"] + ".json"))
        except (OSError, ValueError): old.append("unreadable"); continue
        row = next((x for x in d["files"] if x["path"] == path), None)
        if row is not None: (new if want in map(str, row.values()) else old).append(str(d.get("entry"))[-30:])
    return new, old
while True:
    new, old = look()
    if new and not old: print(time.strftime("%H:%M:%S"), "all", len(new), "tools with this file have live's text"); sys.exit(0)
    if len(sys.argv) < 4 or time.strftime("%H%M") >= sys.argv[3]: print(time.strftime("%H:%M:%S"), len(new), "new,", len(old), "OLD:", old[:3]); sys.exit(1)
    time.sleep(30)
