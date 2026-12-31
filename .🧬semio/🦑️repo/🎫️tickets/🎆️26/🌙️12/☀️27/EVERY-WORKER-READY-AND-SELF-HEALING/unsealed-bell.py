#!/usr/bin/env python3
"""🔔️ Watches from the published records only the machines whose sync sends nothing because it is "unsealed": rings when one publishes another ground than at the start, or when its journal grows. Usage: unsealed-bell.py <hours> [once] [g1-m02,…]"""
import json, os, sys, time
S = "/Users/Shared/semio-store/v1/origins/"; W = (sys.argv[3] if len(sys.argv) > 3 else "g1-m01,g1-m02,g1-m06,g1-m11,g1-m12,g1-m17,g1-m20,g1-m22").split(",")
t = lambda x: time.strftime("%d. %T", time.localtime(x))
def ground(m):
    a = json.load(open(S + m + "/attest.json")); return a.get("publishGround"), a.get("publishCode"), a["wallMs"] / 1000, a.get("daemonDigest", "")[:8]
def journal(m):
    d = S + m + "/segments/"; f = sorted(n for n in os.listdir(d) if not n.startswith("._")); return (len(f), f[-1], os.path.getsize(d + f[-1]), os.path.getmtime(d + f[-1])) if f else (0, "", 0, 0)
first = {}
for m in W:
    try: g, j = ground(m), journal(m); first[m] = (g[0], j[:3]); print(m, "ground", g[0], "code", g[1], "program", g[3], "record of", t(g[2]), "| journal", j[1], j[2], "bytes, last written", t(j[3]), "OLD RECORD" if time.time() - g[2] > 900 else "", flush=True)
    except (OSError, ValueError, KeyError) as e: print(m, "no record", type(e).__name__, flush=True)
if "once" in sys.argv: sys.exit(0)
end = time.time() + float(sys.argv[1]) * 3600; seen = {}
while time.time() < end:
    for m in first:
        try: now = (ground(m)[0], journal(m)[:3])
        except (OSError, ValueError, KeyError): continue
        if now != first[m]:
            seen[m] = seen.get(m, 0) + 1
            if seen[m] >= 2: print(t(time.time()), "RING", m, "was", first[m], "now", now, flush=True); sys.exit(1)
        else: seen.pop(m, None)
    time.sleep(5)
print("quiet end")
