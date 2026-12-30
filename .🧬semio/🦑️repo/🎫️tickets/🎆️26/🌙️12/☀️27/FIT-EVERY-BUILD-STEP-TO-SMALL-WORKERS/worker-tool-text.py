"""🔏️ Reads through the mesh the list of one sealed tool of a worker and says whose text of the given files it holds. Usage: worker-tool-text.py <origin> <stage name> <entry folder>. Reads only, two calls."""
import base64, hashlib, json, os, subprocess, sys, time
R = os.path.expanduser("~/Documents/semio/"); H = os.path.expanduser("~/.local/share/semio/"); B = ".🧬semio/🦑️repo/⚡️cache/implementation/"; origin, stage, entry = sys.argv[1:]
sha = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None
def read(path):
    for wait in (120, 300):
        try: t = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": [path]}, ensure_ascii=False), "--json", "--language=en"], capture_output=True, text=True, errors="replace", cwd=R, timeout=wait).stdout
        except subprocess.TimeoutExpired: continue
        if "{" not in t: continue
        r = json.loads(t[t.index("{"):]); r = (r.get("data") or r).get("result") or r; x = next((x for x in r.get("files") or r.get("rows") or [] if x["path"] == path), {})
        if x.get("base64"): return json.loads(base64.b64decode(x["base64"]))
        sys.exit(f"{origin}: not readable: {x.get('error')} {x.get('bytes')} bytes")
    sys.exit(f"{origin}: no answer in time")
c = read(B + entry + "/current.json"); local = R + B + entry + "/" + c["digest"] + ".json"; same = os.path.exists(local); d = json.load(open(local)) if same else read(B + entry + "/" + c["digest"] + ".json")
print(origin, "tool", str(d.get("entry"))[-34:], "| promoted", time.strftime("%H:%M:%S", time.localtime(c["promotedAtMs"] / 1000)), "| list", c["digest"][:12], "known on the hub too" if same else "only there"); files = {x["path"]: set(map(str, x.values())) for x in d["files"]}
for k in json.load(open(H + stage + "/stage.json"))["bases"]:
    if "🧪" in k: continue
    print("  ", k[-52:], "| not in the tool" if k not in files else "| THE STAGE'S TEXT" if sha(H + stage + "/tree/" + k) in files[k] else "| live's text" if sha(R + k) in files[k] else "| another text: " + str(sorted(v for v in files[k] if len(v) == 64))[:20])
