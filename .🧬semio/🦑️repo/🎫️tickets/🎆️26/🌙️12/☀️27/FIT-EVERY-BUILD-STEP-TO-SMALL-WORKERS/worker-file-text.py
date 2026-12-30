"""🔏️ Reads through the mesh the small source files of a stage on one worker, with the time its tools were renewed, and says whose text they hold. Usage: worker-file-text.py <origin> <stage name>. Reads only, one call."""
import base64, glob, hashlib, json, os, subprocess, sys, time
R = os.path.expanduser("~/Documents/semio/"); H = os.path.expanduser("~/.local/share/semio/") + sys.argv[2]; B = ".🧬semio/🦑️repo/⚡️cache/implementation/"; origin = sys.argv[1]
sha = lambda b: hashlib.sha256(b).hexdigest(); disk = lambda p: sha(open(p, "rb").read()) if os.path.exists(p) else None
wanted = [k for k in json.load(open(H + "/stage.json"))["bases"] if "🧪" not in k]; pointers = [f[len(R):] for f in glob.glob(R + B + "*/current.json")]
t = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": wanted + pointers}, ensure_ascii=False), "--json", "--language=en"], capture_output=True, text=True, errors="replace", cwd=R, timeout=300)
if "{" not in t.stdout: sys.exit(f"{origin}: no answer, exit {t.returncode}: {t.stderr[-300:]}")
r = json.loads(t.stdout[t.stdout.index("{"):]); r = (r.get("data") or r).get("result") or r; rows = {x["path"]: x for x in r.get("files") or r.get("rows") or []}; print(origin, "read at", time.strftime("%H:%M:%S"), "| rows", len(rows), "of", len(wanted + pointers))
for k in wanted:
    x = rows.get(k, {}); b = base64.b64decode(x["base64"]) if x.get("base64") else None
    print("  ", k[-46:], "|", x.get("error", "no row") if b is None else "THE STAGE'S TEXT" if sha(b) == disk(H + "/tree/" + k) else "live's text" if sha(b) == disk(R + k) else "another text", "| names the booking" if b and "bookBuildDiskV1".encode() in b else "")
for k in pointers:
    x = rows.get(k, {})
    if x.get("base64"): p = json.loads(base64.b64decode(x["base64"])); print("   tool", k.split("/")[-2][:8], "renewed", time.strftime("%d. %H:%M:%S", time.localtime(p["promotedAtMs"] / 1000)), p["digest"][:12])
