"""🩹️ Copies files that manifests, `mod` lines and includes name but this machine never received from the fleet machine holding the newest copy; it never overwrites. `--watch` keeps doing so, asking again for a file no machine had only every 15 minutes."""
import base64, hashlib, json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

WATCH = "--watch" in sys.argv
ROOTS = [x for x in sys.argv[1:] if x != "--watch"] or ["🧰️framework", "✏️s/🔌️plugins/🌍️gis", "✏️s/🧑‍💻dev", "🌎️hub"]
HOSTS = ["g1-m%02d" % i for i in (1, 2, 3, 4, 5, 6, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21, 22)] + ["g1-server"]

def call(host, verb, payload):
    out = subprocess.run(["repo", "fleet", "mesh", "call", host, verb, "--input=" + json.dumps(payload, ensure_ascii=False), "--json"], capture_output=True, text=True, timeout=120, env={**os.environ, "SEMIO_LANGUAGE": "en"}).stdout
    return json.loads(out[out.index("{"):])["result"]


def missing():
    found = {}
    def need(owner, path):
        path = os.path.normpath(path)
        if not os.path.lexists(path) and ("tests" not in path or path.endswith("Cargo.toml")): found.setdefault(path, owner)
    for member in re.findall(r'^\s*"([^"\n*]+)",\s*$', open("Cargo.toml").read(), re.M):
        if "/" in member: need("Cargo.toml", member + "/Cargo.toml")
    for root in ROOTS:
        for folder, folders, files in os.walk(root):
            folders[:] = [x for x in folders if x not in ("node_modules", "target") and "generated" not in x]
            for name in files:
                path = folder + "/" + name
                if name == "Cargo.toml":
                    for rel in re.findall(r'path\s*=\s*"(\.\.?/[^"]+)"', open(path).read()):
                        need(path, folder + "/" + rel + ("" if rel.endswith(".rs") else "/Cargo.toml"))
                elif name.endswith(".rs"):
                    text = open(path, errors="replace").read()
                    for rel in re.findall(r'^#\s*\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))? )?mod \w+;', text, re.M): need(path, folder + "/" + rel)
                    for rel in re.findall(r'^[^/\n]*include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)', text, re.M): need(path, folder + "/" + rel)
                elif name.endswith((".ts", ".tsx")) and "tests" not in folder:
                    text = open(path, errors="replace").read()
                    for rel in re.findall(r'^(?:import|export)\b[^;"\'`]*?["\'](\.\.?/[^"\'?*]+\.(?:tsx?|json|css|mjs))["\']', text, re.M): need(path, folder + "/" + rel)
    return found


def locate(paths):
    folders = sorted({os.path.dirname(p) for p in paths})
    def ask(host):
        try: return host, {row["dir"] + "/" + e[0]: e[3] for i in range(0, len(folders), 40) for row in call(host, "listing", {"dirs": folders[i:i + 40]})["rows"] for e in row.get("entries", [])}
        except Exception: return host, {}
    with ThreadPoolExecutor(6) as pool: answers = list(pool.map(ask, HOSTS))
    return {p: max(((seen[p], host) for host, seen in answers if p in seen), default=(0, None))[1] for p in paths}


def write(row, body):
    open(row["path"], "wb").write(body)
    os.utime(row["path"], (row["mtimeMs"] / 1000,) * 2)


def pull(host, folder):
    todo, files = [folder], []
    while todo:
        batch, todo = todo[:40], todo[40:]
        for row in call(host, "listing", {"dirs": batch})["rows"]:
            for name, kind, *_ in row.get("entries", []):
                path = row["dir"] + "/" + name
                if kind == "d":
                    if name not in ("node_modules", "target", "🧾️store", ".🧾️store") and "generated" not in name and not os.path.isdir(path): todo.append(path)
                elif not os.path.lexists(path) and "/.🧾️store/" not in path: files.append(path)
    for i in range(0, len(files), 8):
        for row in call(host, "read", {"paths": files[i:i + 8]})["rows"]:
            raw = row[next(k for k in ("content", "text", "data", "base64") if k in row)]
            body = raw.encode()
            if hashlib.sha256(body).hexdigest() != row["sha256"]: body = base64.b64decode(raw)
            if hashlib.sha256(body).hexdigest() != row["sha256"] or os.path.lexists(row["path"]): continue
            os.makedirs(os.path.dirname(row["path"]), exist_ok=True)
            write(row, body)
            print("restored", host, row["path"], len(body), flush=True)


absent = {}
while True:
    gaps = {p: o for p, o in missing().items() if time.time() - absent.get(p, 0) > 900}
    held = {p: h for p, h in locate(gaps).items() if h} if gaps else {}
    for path in gaps.keys() - held.keys(): absent[path] = time.time()
    for host, folder in sorted({(h, os.path.dirname(p)) for p, h in held.items()}):
        try: pull(host, folder)
        except Exception as error: print("RETRY", host, folder, str(error)[:120], flush=True)
    if held: continue
    if not WATCH: break
    time.sleep(20)
for path, owner in sorted(gaps.items()): print("NOWHERE", path, "<-", owner)
