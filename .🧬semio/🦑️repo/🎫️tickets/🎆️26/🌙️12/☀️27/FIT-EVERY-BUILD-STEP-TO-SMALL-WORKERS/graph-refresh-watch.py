"""🕸️ Follows the graph refresh of this machine until it ends or the selected graph changes; prints one line per change. Reads only. Usage: graph-refresh-watch.py HH:MM"""
import json, os, re, sys, time
R = os.path.expanduser("~/Documents/semio/.cache/"); S = R + "b/g/m/selected"; G = R + "f/graph-server/"
def read(p):
    try: return json.load(open(p))
    except Exception: return None
def mark(): s = os.stat(S); return (s.st_mtime_ns, s.st_ino)
def say(*w): print(time.strftime("%H:%M:%S"), *w, flush=True)
first = mark(); state = None; stage = 0; said = 0; say("selected graph of", time.strftime("%d %b %H:%M:%S", time.localtime(first[0] / 1e9)))
while time.strftime("%H:%M") < sys.argv[1]:
    s = read(G + "serve-state.json") or {}; now = (s.get("reading"), json.dumps(s.get("backoff")))
    if now != state: say("reading:", now[0], "| pause:", now[1][:160]); state = now
    if mark() != first: say("THE GRAPH IS RENEWED:", time.strftime("%H:%M:%S", time.localtime(mark()[0] / 1e9))); break
    stop = read(G + "read-stop.json")
    if stop and stop["atMs"] / 1000 > time.time() - 60: say("STOPPED:", stop["verdict"], stop["reason"]["en"]); break
    try:
        t = open(G + "read.log", errors="replace").read(); n = [int(x) for x in re.findall(r"store-stage:(\d+)", t)]; k = max(n) if n else 0
        if time.time() - said > 300: said = time.time(); say("highest step of the package store", k, "| last:", [l for l in t.splitlines() if l.strip()][-1][:140])
    except Exception: pass
    time.sleep(5)
