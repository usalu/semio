#!/usr/bin/env python3
"""🛑️ Guards the machines whose sync is "unsealed" (it receives and sends nothing) by the standing word of the main session (31 December, 00:36): when one of exactly these machines writes at least one real new entry to its journal, it gives that machine alone `sync-off` through the mesh, once, and writes down what went out (time, operation, path). A changed record without an entry only rings. Reads the store otherwise. Usage: unsealed-guard.py <hours> [--store <origins folder>] [--mesh <command>] [--machines a,b]"""
import json, os, subprocess, sys, time
A = sys.argv; opt = lambda n, d: A[A.index(n) + 1] if n in A else d
S = opt("--store", "/Users/Shared/semio-store/v1/origins").rstrip("/") + "/"; MESH = opt("--mesh", os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.sh")); EIGHT = {"g1-m01", "g1-m02", "g1-m06", "g1-m11", "g1-m12", "g1-m17", "g1-m20", "g1-m22"}
W = [m for m in opt("--machines", ",".join(sorted(EIGHT))).split(",") if m in EIGHT]; OUT = opt("--out", os.path.join(os.path.dirname(os.path.abspath(__file__)), "unsealed-sent.jsonl")); say = lambda *a: print(time.strftime("%d. %T"), *a, flush=True)
def sizes(m): d = S + m + "/segments/"; return {n: os.path.getsize(d + n) for n in os.listdir(d) if n.endswith(".jsonl") and not n.startswith("._")}
def ground(m):
    try: return json.load(open(S + m + "/attest.json")).get("publishGround")
    except (OSError, ValueError): return "?"
def entries(m, before):
    found = []
    for n, size in sizes(m).items():
        if size <= before.get(n, 0): continue
        with open(S + m + "/segments/" + n, "rb") as f:
            f.seek(before.get(n, 0))
            for line in f.read().split(b"\n"):
                try: e = json.loads(line)
                except ValueError: continue
                if e.get("path") and e.get("operation") and e.get("hlc"): found.append(e)
    return found
base = {m: sizes(m) for m in W}; grounds = {m: ground(m) for m in W}; off = set(); say("guarding", " ".join(f"{m[3:]}:{grounds[m]}:{len(base[m])}" for m in W)); end = time.time() + float(A[1]) * 3600
while time.time() < end and len(off) < len(W):
    for m in W:
        if m in off: continue
        try: new = entries(m, base[m])
        except OSError: continue
        if new:
            off.add(m); say("SENDING", m, len(new), "new entries, first", new[0]["operation"], new[0]["path"][-120:]); began = time.time()
            try: r = subprocess.run([MESH, "call", m, "sync-off"], stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120); say("sync-off", m, "exit", r.returncode, "after", round(time.time() - began, 1), "s:", (r.stdout.strip().split("\n")[-1] or r.stderr)[:300])
            except (OSError, subprocess.TimeoutExpired) as error: say("SYNC-OFF FAILED", m, repr(error)[:200])
            for _ in range(int(opt("--after", "6"))): time.sleep(5)
            sent = entries(m, base[m])
            with open(OUT, "a") as f:
                for e in sent: f.write(json.dumps({"machine": m, "at": time.strftime("%Y-%m-%dT%H:%M:%S", time.localtime(int(e["hlc"].split("-")[0]) / 1000)), "operation": e["operation"], "path": e["path"], "sha256": e.get("sha256"), "base": e.get("base")}, ensure_ascii=False) + "\n")
            say("RING", m, "went out in all:", len(sent), "written to", os.path.basename(OUT)); continue
        g = ground(m)
        if g != grounds[m] and g != "?": say("RING record only", m, grounds[m], "->", g, "(no entry in its journal, nothing done)"); grounds[m] = g
    time.sleep(2)
