"""🚑️ Does every machine run the healer that lies on live? Reads only; asks no process anything and starts none.

usage: python3 -I healer-runs-new.py --landed <YYYY-MM-DDTHH:MM> [--store <folder>]   on the hub: every machine, from the store alone
       python3 -I healer-runs-new.py --here [--wanted <sha256>] [--root <repo>]       on one machine: the running one against its own file

The store knows only WHEN a healer started, so it can prove that one is old (started before the landing), never that it is new: the file may have come after the start. The machine itself knows the checksum of the running one (`.cache/f/sidecars/fleet-mesh.json`, `entrySha256`).
Exit 0 all new, only with --here; 1 an old one runs; 3 not proven: ask the machine itself.
"""
import argparse, hashlib, json, os, subprocess, sys, time

ENTRY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs"


def read(path):
    try:
        with open(path, encoding="utf8") as file:
            return json.load(file)
    except (OSError, ValueError):
        return None


def clock(milliseconds):
    return time.strftime("%d %H:%M:%S", time.localtime(milliseconds / 1000))


def runs(pid):
    """🫀️ Whether this number still belongs to a healer, not to a later process with the same number."""
    line = subprocess.run(["ps", "-ww", "-o", "command=", "-p", str(pid)], capture_output=True, env={**os.environ, "LC_ALL": "en_US.UTF-8"}).stdout
    return "🚑️healer/🟨️.mjs".encode() in line


def here(root, wanted):
    record = read(os.path.join(root, ".cache/f/sidecars/fleet-mesh.json"))
    try:
        with open(os.path.join(root, ENTRY), "rb") as file:
            disk = hashlib.sha256(file.read()).hexdigest()
    except OSError:
        disk = None
    if record is None or not record.get("entrySha256") or not runs(record["pid"]):
        print("NOT PROVEN: no running healer with a record on this machine / NICHT BELEGT: kein laufender Healer mit Eintrag")
        return 3
    running = record["entrySha256"]
    print(f"running {running[:12]} since {clock(record['startedMs'])}, file {str(disk)[:12]}, wanted {(wanted or disk or '?')[:12]}")
    if wanted and disk != wanted:
        print("OLD FILE: the landing has not arrived here / ALTE DATEI: Die Landung ist hier noch nicht angekommen")
        return 1
    if running != disk:
        print("OLD HEALER RUNS: it needs one start / ALTER HEALER LÄUFT: Er braucht einen Neustart")
        return 1
    print("NEW HEALER RUNS / NEUER HEALER LÄUFT")
    return 0


def fleet(store, landed):
    origins, now, old, open_ = os.path.join(store, "v1/origins"), time.time() * 1000, 0, 0
    for origin in sorted(os.listdir(origins)):
        state, attest = read(os.path.join(origins, origin, "sidecars.json")), read(os.path.join(origins, origin, "attest.json"))
        if state is None or attest is None:
            continue
        silent = (now - attest["wallMs"]) / 60000
        row = next((row for row in state.get("roles", []) if row["name"] == "fleet-mesh"), None)
        if row is None or row.get("state") != "running" or not row.get("startedMs"):
            word, open_ = "NOT PROVEN, no running healer named", open_ + 1
        elif silent > 60:
            word, open_ = f"NOT PROVEN, silent for {silent:.0f} min; last known start {clock(row['startedMs'])}", open_ + 1
        elif row["startedMs"] < landed:
            word, old = f"OLD, runs since {clock(row['startedMs'])}", old + 1
        else:
            word, open_ = f"started {clock(row['startedMs'])}, after the landing: ask the machine with --here", open_ + 1
        print(f"{origin:10} {word}")
    print(f"{old} old, {open_} to be asked / {old} alt, {open_} zu fragen")
    return 1 if old else 3


parser = argparse.ArgumentParser()
parser.add_argument("--here", action="store_true")
parser.add_argument("--wanted")
parser.add_argument("--root", default=os.path.expanduser("~/Documents/semio"))
parser.add_argument("--store", default="/Users/Shared/semio-store")
parser.add_argument("--landed")
words = parser.parse_args()
if not words.here and not words.landed:
    parser.error("--landed or --here")
sys.exit(here(words.root, words.wanted) if words.here else fleet(words.store, time.mktime(time.strptime(words.landed, "%Y-%m-%dT%H:%M")) * 1000))
