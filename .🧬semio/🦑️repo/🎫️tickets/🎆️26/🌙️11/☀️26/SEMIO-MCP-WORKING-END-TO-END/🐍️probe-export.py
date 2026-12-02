"""🔬️ Runs create then export of a note against a copied native binary on a private folder, sampling the server during the export. Usage: python3 🐍️probe-export.py <binary> <env.json> <folder> <sample-out>"""
import json, os, subprocess, sys, threading, time, queue
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
ARGS = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]["args"]
pick = lambda name: ARGS[ARGS.index(name) + 1]
binary, envfile, folder, sample_out = sys.argv[1:5]
os.makedirs(folder, exist_ok=True)
policy = os.environ.get("POLICY") or os.path.join(os.path.dirname(os.path.join(ROOT, pick("--operation-policy"))), "🏛️host-driver-policy.json")
env = {**os.environ, **json.load(open(envfile))}
proc = subprocess.Popen([binary, "stdio", "--folder", folder, "--scopes", pick("--scopes"), "--operation-policy", pick("--operation-policy"), "--host-driver-policy", policy], cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(os.path.join(HERE, "🗑️generated", "probe-export-stderr.txt"), "w"), text=True, bufsize=1)
lines = queue.Queue()
threading.Thread(target=lambda: [lines.put(line) for line in proc.stdout], daemon=True).start()
def send(obj): proc.stdin.write(json.dumps(obj) + "\n"); proc.stdin.flush()
T0 = time.time()
def wait(id_, limit):
    end = time.time() + limit
    while time.time() < end:
        try: msg = json.loads(lines.get(timeout=1))
        except (queue.Empty, ValueError): continue
        if msg.get("id") == id_: return msg
        if "id" not in msg: print(json.dumps({"t": round(time.time() - T0, 1), "note": msg}, ensure_ascii=False)[:400], flush=True)
    return {"error": "timeout"}
send({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "0"}}})
wait(0, 120)
send({"jsonrpc": "2.0", "method": "notifications/initialized"})
def call(i, name, arguments, limit=400):
    t = time.time()
    send({"jsonrpc": "2.0", "id": i, "method": "tools/call", "params": {"name": name, "arguments": arguments, "_meta": {"progressToken": "p" + str(i)}}})
    reply = wait(i, limit)
    print(json.dumps({"call": name, "seconds": round(time.time() - t, 2), "reply": reply}, ensure_ascii=False)[:1500], flush=True)
for attempt in range(40):
    t = time.time()
    send({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "artifact_create", "arguments": {"artifactId": "exp-note-1", "kind": "s.note.note"}}})
    r = wait(1, 400)
    print(json.dumps({"call": "artifact_create", "seconds": round(time.time() - t, 2), "reply": r}, ensure_ascii=False)[:600], flush=True)
    if not r.get("result", {}).get("isError") and "error" not in r: break
    time.sleep(10)
def sampler():
    for n in range(int(os.environ.get("SAMPLES", "3"))):
        time.sleep(float(os.environ.get("SAMPLE_EVERY", "25")))
        subprocess.run(["sample", str(proc.pid), "5", "-file", f"{sample_out}.{n}.txt"], capture_output=True)
threading.Thread(target=sampler, daemon=True).start()
call(2, "artifact_export", {"artifactId": "exp-note-1"}, 300)
proc.terminate()
