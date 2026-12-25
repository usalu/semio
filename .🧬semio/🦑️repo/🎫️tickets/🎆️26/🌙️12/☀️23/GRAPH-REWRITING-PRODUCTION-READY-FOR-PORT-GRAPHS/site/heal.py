"""🩹️ Bundles the site and, while the bundler misses an export because one half of another machine's change has not arrived here, takes that file from a fleet peer that has the export, into the copy only. Usage: python3 heal.py <log> [<destination>]"""
import base64, json, os, re, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__)); copy = os.path.expanduser("~/.g/rewrite")
for attempt in range(16):
    with open(sys.argv[1], "w") as log: code = subprocess.call(["sh", here + "/dist.sh", *sys.argv[2:]], stdout=log, stderr=log)
    text = open(sys.argv[1], encoding="utf8", errors="replace").read()
    if code == 0: print("bundled"); sys.exit(0)
    found = re.search(r'\): "([\w$]+)" is not exported by "([^"]+)"', text)
    lost = re.search(r'Could not resolve "', text)
    if found:
        name, path = found.group(1), os.path.relpath(os.path.normpath(os.path.join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript", found.group(2))), copy)
        for peer in ("g1-m02", "g1-m22", "g1-m20", "g1-m17", "g1-m16"):
            done = subprocess.run(["repo", "fleet", "mesh", "call", peer, "read", "--input=" + json.dumps({"paths": [path]}, ensure_ascii=False), "--json"], capture_output=True, text=True, env={**os.environ, "SEMIO_LANGUAGE": "en"})
            try: data = base64.b64decode(json.loads(done.stdout)["result"]["rows"][0]["base64"])
            except Exception: continue
            if name.encode() in data:
                open(os.path.join(copy, path), "wb").write(data); print("took", name, "from", peer, path[-90:]); break
        else: print("no peer has", name, "in", path); sys.exit(1)
    elif lost: subprocess.call(["python3", "-I", here + "/fetch-imports.py", copy, "🧰️framework/🛍️products/💻️os", "🧰️framework/🔨️modules", "✏️s/🧑‍💻dev"])
    else: print(text[-1500:]); sys.exit(1)
