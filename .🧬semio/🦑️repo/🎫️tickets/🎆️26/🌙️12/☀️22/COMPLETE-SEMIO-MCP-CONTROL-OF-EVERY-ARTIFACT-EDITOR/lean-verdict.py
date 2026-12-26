#!/usr/bin/env python3
"""⚖️Note linked with thin LTO against note linked lean: waits for `note-lean ok`, measures both with the built gateway and writes
🗑️generated/editors/wave-link-profile (`lean` or `thin`) with the table beside it in 🗑️generated/measure/lean-verdict/. `lean` needs every row
(load of 0, 1 and 7 edits, undo and action_prepare on a 2-edit note) to take at most 5 % more guest fuel and nothing to fail that works with thin LTO."""
import os, pathlib, re, subprocess, sys, time
T = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path("/Users/ueli/Documents/semio")
N = ROOT / ".cache/native-mcp"
OUT = T / "🗑️generated/measure/lean-verdict"
EDITORS = T / "🗑️generated/editors"
MODELS = {"thin": N / "local-models/note/location.local-test.json", "lean": N / "local-models/note-lean/location.local-test.json"}
CATALOG = N / "src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
GATEWAY = N / "gateway-built"
ROWS = ["load0", "load1", "load7", "action_prepare", "undo"]

def say(text):
    OUT.mkdir(parents=True, exist_ok=True)
    with open(OUT / "table.txt", "a") as table:
        table.write(text + "\n")

def quiet():
    while (N / "heavy-link.lock").exists():
        time.sleep(15)

def run(args, env, limit):
    try:
        return subprocess.run([str(a) for a in args], env={**os.environ, **env}, cwd=ROOT, capture_output=True, text=True, errors="replace", timeout=limit).stdout
    except subprocess.TimeoutExpired:
        return ""

def measure(name):
    env = {"SOAK_MODELS": str(MODELS[name]), "SOAK_CATALOG": str(CATALOG), "SEMIO_LOAD_TRACE": "1", "SEMIO_GUEST_PROFILE": "1", "OPEN_LIMIT_MS": "1800000"}
    rows = {}
    for edits in (0, 1, 7):
        quiet()
        cut, opened = OUT / f"{name}-cut{edits}", OUT / f"{name}-open{edits}"
        run(["python3", T / "runtime-soak/cut-log.py", T / "cancel-wedge/workspace-semio/events.semio", edits + 1, cut], env, 300)
        answer = run(["node", T / "load-series/open.mjs", cut, opened, GATEWAY], env, 2400)
        ok = re.search(r"^history_get [0-9.]+s ok", answer, re.M) is not None
        fuel = re.search(r"fuel=(\d+)", run(["python3", T / "load-series/summary.py", opened / "server.log"], env, 300))
        rows[f"load{edits}"] = (ok, int(fuel[1]) / 1e6 if fuel else None)
        say(f"{name} load{edits}: {'ok' if ok else 'FAILED'} {rows[f'load{edits}'][1]} Mfuel")
    quiet()
    verbs = run(["sh", T / "jobs-live.sh", OUT / f"{name}-verbs", MODELS[name], CATALOG, GATEWAY, "2"], {**env, "SCRIPT": "measure-verbs-answers.mjs"}, 3600)
    for verb in ("action_prepare", "undo"):
        line = re.search(rf"call Mfuel (\S+)\n2-{verb} [0-9.]+s (ok|ERR)([^\n]*)", verbs)
        ok = bool(line) and line[2] == "ok" and "job FAILED" not in line[3]
        fuel = float(line[1]) if line and line[1] != "-" else None
        rows[verb] = (ok, fuel)
        say(f"{name} {verb}: {'ok' if ok else 'FAILED'} {fuel} Mfuel")
    return rows

status = EDITORS / "wave-status.txt"
while not (status.exists() and "note-lean ok" in status.read_text(errors="replace")):
    time.sleep(30)
say(f"note-lean ok seen {time.ctime()}")
thin, lean = measure("thin"), measure("lean")
reasons = []
for row in ROWS:
    (thin_ok, thin_fuel), (lean_ok, lean_fuel) = thin[row], lean[row]
    if thin_ok and not lean_ok:
        reasons.append(f"{row} fails only lean")
    elif thin_fuel is None or lean_fuel is None:
        reasons.append(f"{row} has no fuel figure")
    elif lean_fuel > thin_fuel * 1.05:
        reasons.append(f"{row} {lean_fuel / thin_fuel - 1:+.1%}")
    if not thin_ok and not lean_ok:
        say(f"note: {row} fails with both links")
    say(f"{row}: thin {thin_fuel} lean {lean_fuel} Mfuel")
verdict = "thin" if reasons else "lean"
(EDITORS / "wave-link-profile").write_text(verdict + "\n")
say(f"verdict {verdict} {time.ctime()} {'; '.join(reasons)}")
