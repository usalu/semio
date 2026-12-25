"""The three large energy crates of one component build, one line per state reached: compiling (a rustc of that crate holds over 300 MB; a waiting wrapper does not
count), refused (its memory growth was cancelled), compiled (its unit, looked up since the start, is in the unit cache).
usage: python3 -I large-crates.py <build log> <since HH:MM>"""
import json, os, re, subprocess, sys, time
CRATES = ["semio_s_artifact_energy_model_snapshot_state", "semio_s_artifact_energy_model_snapshot", "semio_s_artifact_energy_model_mutations", "semio_hub_energy", "semio_hub_energy_component"]
M = os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m/u")
since = time.mktime(time.strptime(time.strftime("%Y-%m-%d ") + sys.argv[2], "%Y-%m-%d %H:%M")) * 1000
processes = subprocess.run(["ps", "-axo", "rss=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines()
log = open(sys.argv[1], errors="replace").read()
keys = {}
for name in ("lookups.1.jsonl", "lookups.jsonl"):
    path = os.path.join(M, "y", name)
    for line in open(path, errors="replace") if os.path.exists(path) else []:
        try: row = json.loads(line)
        except ValueError: continue
        if row["atMs"] >= since and row.get("key"): keys.setdefault(row.get("crate", "").replace("-", "_").split("@")[0], set()).add(row["key"])
for crate in CRATES:
    short = crate.removeprefix("semio_s_artifact_energy_")
    if any(f"--crate-name {crate} " in row and int(row.split()[0]) > 300_000 for row in processes): print("compiling " + short)
    if re.search(rf"{crate}\b[^\n]*grant growth was cancelled", log): print("refused " + short)
    if any(os.path.isdir(os.path.join(M, "e", key[:2], key)) for key in keys.get(crate, ())): print("compiled " + short)
