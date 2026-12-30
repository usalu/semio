"""🥇️ Waits for the first workers that have a given live file AND serve tools built from their own replica, then shows what their agent log says about a collector. Usage: first-renewed-worker.py <repo path> <collector id> <how many> <until HHMM>. Reads only; one mesh call at a time."""
import hashlib, json, os, re, subprocess, sys, time
R = os.path.expanduser("~/Documents/semio/"); path, collector, many, until = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]; want = hashlib.sha256(open(R + path, "rb").read()).hexdigest(); done, later = [], set()
def repo(*words, wait=90):
    try: t = subprocess.run(["repo", *words, "--json", "--language=en"], capture_output=True, text=True, errors="replace", timeout=wait, cwd=R).stdout
    except subprocess.TimeoutExpired: return {}
    return json.loads(t[t.index("{"):]) if "{" in t else {}
def rows(o, out):
    if isinstance(o, dict):
        if "origin" in o and "stage" in o and "attempts" in o: out[o["origin"]] = o
        for v in o.values(): rows(v, out)
    elif isinstance(o, list): [rows(v, out) for v in o]
    return out
def answer(d): return (d.get("data") or d).get("result") or {}
while len(done) < many and time.strftime("%H%M") < until:
    for origin, o in sorted(rows(repo("fleet", "status", "--section=workers"), {}).items()):
        if origin in done or len(done) >= many or not str((o.get("serving") or {}).get("en")).startswith("serves:"): continue
        got = answer(repo("fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": [path]}, ensure_ascii=False)))
        if not any(f.get("sha256") == want for f in got.get("files") or got.get("rows") or []): later.add(origin); continue
        log = next((f.get("tail") or [] for f in answer(repo("fleet", "mesh", "call", origin, "log")).get("files") or [] if f["name"] == "sidecars/build-agent.log"), [])
        done.append(origin); print(time.strftime("%H:%M:%S"), origin, "has the text and serves its own tools; free", round(((o.get("disk") or {}).get("freeBytes") or 0) / 2 ** 30, 1), "GiB"); [print("   ", l[:260]) for l in log if collector in l][-6:]; sys.stdout.flush()
    if len(done) < many: time.sleep(120)
print("done", done, "| served but without the text at some look:", sorted(later)); sys.exit(0 if len(done) >= many else 1)
