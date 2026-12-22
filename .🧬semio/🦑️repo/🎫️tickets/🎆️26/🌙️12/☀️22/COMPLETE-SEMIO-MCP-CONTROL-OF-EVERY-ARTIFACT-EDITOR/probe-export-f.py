"""🔬️ Exports one artifact of a private copy of the folder workspace through a given gateway binary and timestamps every load-trace line. Usage: python3 probe-export-f.py <binary> <env-of-pid> <artifactId> [sample-seconds]"""
import ctypes, json, os, queue, shutil, subprocess, sys, threading, time
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
OUT = os.path.join(HERE, "🗑️generated", "F")
ARGS = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]["args"]
pick = lambda name: ARGS[ARGS.index(name) + 1]
binary, pid, artifact = sys.argv[1:4]
sample_at = [float(value) for value in sys.argv[4:]]
def process_environment(identity):
    libc = ctypes.CDLL(None, use_errno=True)
    query = (ctypes.c_int * 3)(1, 49, identity)
    size = ctypes.c_size_t(1 << 20)
    buffer = ctypes.create_string_buffer(size.value)
    if libc.sysctl(query, 3, buffer, ctypes.byref(size), None, 0): raise OSError(ctypes.get_errno(), "process arguments")
    return dict(item.split("=", 1) for item in buffer.raw[4:size.value].decode("utf-8", "replace").split("\0") if "=" in item)
owner = process_environment(int(pid))
env = {**os.environ, **{key: owner[key] for key in ("SEMIO_PLUGIN_CATALOG", "SEMIO_MCP_COMPONENT_MODELS")}}
env["SEMIO_LOAD_TRACE"] = "1"
os.makedirs(OUT, exist_ok=True)
shutil.rmtree(os.path.join(OUT, "space"), ignore_errors=True)
shutil.copytree(os.path.join(ROOT, pick("--folder"), ".semio"), os.path.join(OUT, "space", ".semio"))
policy = os.path.join(os.path.dirname(os.path.join(ROOT, pick("--operation-policy"))), "🏛️host-driver-policy.json")
proc = subprocess.Popen([binary, "stdio", "--folder", os.path.join(OUT, "space"), "--scopes", pick("--scopes"), "--operation-policy", pick("--operation-policy"), "--host-driver-policy", policy], cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, bufsize=1)
T0 = time.time()
lines = queue.Queue()
trace = open(os.path.join(OUT, "trace.txt"), "w")
threading.Thread(target=lambda: [lines.put(line) for line in proc.stdout], daemon=True).start()
threading.Thread(target=lambda: [(trace.write(f"{time.time() - T0:9.3f} {line[:600]}".rstrip("\n") + "\n"), trace.flush()) for line in proc.stderr], daemon=True).start()
def send(obj): proc.stdin.write(json.dumps(obj) + "\n"); proc.stdin.flush()
def wait(identity, limit):
    end = time.time() + limit
    while time.time() < end:
        try: message = json.loads(lines.get(timeout=1))
        except ValueError: continue
        except queue.Empty:
            if proc.poll() is not None: return {"error": "gateway exited"}
            continue
        if message.get("id") == identity: return message
    return {"error": "timeout"}
send({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "0"}}})
wait(0, 120)
send({"jsonrpc": "2.0", "method": "notifications/initialized"})
started = time.time()
send({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "artifact_export", "arguments": {"artifactId": artifact}}})
def sampler():
    for number, at in enumerate(sample_at):
        time.sleep(max(0.0, started + at - time.time()))
        subprocess.run(["sample", str(proc.pid), "5", "-file", os.path.join(OUT, f"sample.{number}.txt")], capture_output=True)
threading.Thread(target=sampler, daemon=True).start()
print(f"export started at {started - T0:.1f}", flush=True)
reply = wait(1, 400)
print(json.dumps({"seconds": round(time.time() - started, 2), "reply": reply}, ensure_ascii=False)[:900], flush=True)
proc.terminate()
with open(os.path.join(OUT, "trace.txt")) as file: print(json.dumps({"loadPolls": sum(1 for line in file if "[load-trace] poll " in line and " at " in line)}))
