"""📇️ Who names a code digest of <store>/v1/bootstrap/code: every 64-hex word of every small record in the origin folders, the event pins, one `lsof` and the command lines of the hub. Reads only.
usage: nice -n 19 python3 -I named.py <output folder>"""
import json, os, re, subprocess, sys

STORE = "/Users/Shared/semio-store/v1"
out = sys.argv[1]
names = {json.loads(line)["name"] for line in open(out + "/names.jsonl")}
word = re.compile(rb"(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])")
named = {}
def note(digest, who): named.setdefault(digest, set()).add(who)

for origin in sorted(os.listdir(STORE + "/origins")):
    base = STORE + "/origins/" + origin
    if origin.startswith(".") or not os.path.isdir(base): continue
    with os.scandir(base) as entries:
        for entry in entries:
            if entry.name.startswith((".", "collect-owner")) or not entry.name.endswith(".json") or not entry.is_file() or entry.stat().st_size > 1 << 20: continue
            try: data = open(entry.path, "rb").read()
            except OSError: continue
            for found in word.findall(data):
                if found.decode() in names: note(found.decode(), origin + "/" + entry.name)
for found in word.findall(open(STORE + "/bootstrap/event-pins.json", "rb").read()): note(found.decode(), "event-pins.json")
for label, command in (("hub-lsof", ["lsof", "-n", "-P", "-F", "n"]), ("hub-command", ["ps", "-Axww", "-o", "command="])):
    listed = subprocess.run(command, capture_output=True).stdout
    for line in listed.split(b"\n"):
        if b"bootstrap/code/" in line:
            rest = line.split(b"bootstrap/code/", 1)[1].split(b"/")[0].split()[:1]
            if rest: note(rest[0].decode("utf-8", "replace"), label)
json.dump({key: sorted(value) for key, value in named.items()}, open(out + "/named.json", "w"), indent=1)
print(len(named), "digests named")
