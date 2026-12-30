"""👁️ Watches the readiness records of all workers in the fleet store for any new native work: more attempts in stage native, a stage that starts there, or a changed native stage log. Reads only the store on the hub, no worker is called.
Usage: native-watch.py baseline <file> | watch <file> <minutes> [<seconds between looks>]; exit 1 at the first finding, 2 when a look was not possible, 0 when the time is up without one."""
import json, os, sys, time
O = "/Users/Shared/semio-store/v1/origins/"; LOGS = ("ready-log-native.txt", "ready-log-repo-mcp.txt")

def look():
    rows = {}
    for origin in sorted(os.listdir(O)):
        path = O + origin + "/ready.json"
        if not origin.startswith("g") or not os.path.exists(path): continue
        for attempt in range(5):
            try: d = json.load(open(path)); break
            except (OSError, ValueError): time.sleep(1)
        else: rows[origin] = {"unreadable": True}; continue
        logs = {}
        for name in LOGS:
            try: s = os.stat(O + origin + "/" + name); logs[name] = [int(s.st_mtime), s.st_size]
            except FileNotFoundError: logs[name] = None
        rows[origin] = {"stage": d.get("stage"), "state": d.get("state"), "attempts": d.get("attempts"), "refusal": (d.get("refusal") or {}).get("code") if isinstance(d.get("refusal"), dict) else d.get("refusal"), "updated": d.get("updatedMs"), "logs": logs}
    return rows

def findings(old, new):
    for origin, now in new.items():
        was = old.get(origin)
        if was is None: yield origin, "is new in the store"; continue
        if now.get("unreadable") or was.get("unreadable"): continue
        if now["stage"] == "native" and (now["attempts"] or 0) > ((was["attempts"] or 0) if was["stage"] == "native" else 0): yield origin, f"native attempts {was['attempts'] if was['stage'] == 'native' else 0} -> {now['attempts']}"
        if now["stage"] == "native" and now["state"] not in ("waiting", was["state"]) and now["refusal"] != "stage-held": yield origin, f"stage native, state {was['state']} -> {now['state']}"
        if now["logs"]["ready-log-native.txt"] != was["logs"]["ready-log-native.txt"]: yield origin, f"native stage log changed: {was['logs']['ready-log-native.txt']} -> {now['logs']['ready-log-native.txt']}"

mode, file = sys.argv[1:3]
if mode == "baseline":
    rows = look(); json.dump(rows, open(file, "w"), indent=1); print(len(rows), "workers;", "in stage native:", {o: (r.get("attempts"), r.get("refusal")) for o, r in rows.items() if r.get("stage") == "native"}); sys.exit(0 if len(rows) > 15 else 2)
old, end, every, looks, blind = json.load(open(file)), time.time() + float(sys.argv[3]) * 60, float(sys.argv[4]) if len(sys.argv) > 4 else 300, 0, 0
while True:
    new = look(); looks += 1; found = list(findings(old, new)); bad = [o for o, r in new.items() if r.get("unreadable")]
    if found:
        print(time.strftime("%H:%M:%S"), "FOUND"); [print("  ", *row) for row in found]; print("way back: land catalogue-back-stage with apply-stage.py (main session); the old text also lies in ~/.local/share/semio/operation-catalogue-repair-stage-rollback-2026-12-29/"); sys.exit(1)
    blind = blind + 1 if len(new) < len(old) or bad else 0
    if blind >= 2: print(time.strftime("%H:%M:%S"), "cannot see all workers:", len(new), "of", len(old), bad); sys.exit(2)
    if time.time() + every > end: silent = [o for o, r in new.items() if time.time() * 1000 - (r.get("updated") or 0) > 900_000]; print(time.strftime("%H:%M:%S"), looks, "looks, nothing found; records older than 15 minutes:", silent); sys.exit(0)
    time.sleep(every)
