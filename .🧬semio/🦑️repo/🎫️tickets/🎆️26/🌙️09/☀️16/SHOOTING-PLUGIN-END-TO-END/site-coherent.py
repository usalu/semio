"""🧷️ Finds TypeScript files of the build copy that import modules no machine has published yet and takes, in the copy only, their newest published version whose relative imports all exist. Usage (repo root): python3 -I <this file> <copy> [--apply]"""
import collections, hashlib, json, os, re, sys, time

copy, store = os.path.abspath(sys.argv[1]), "/Volumes/semio-store/v1"
roots = ("🧰️framework", "✏️s/🔌️plugins/🎥️shooting", "✏️s/🧑‍💻dev")
skipped = ("node_modules", "🧪️tests", "🤖️generated", "🧪️testing", "📖️stories", "target")
code = re.compile(r'(?:\bfrom|\bimport)\s*\(?\s*"(\.{1,2}/[^"\\]+)"')


def plain(text):
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def missing(folder, text):
    lost = []
    for path in code.findall(plain(text)):
        target = os.path.normpath(os.path.join(folder, path.split("?")[0]))
        if "🤖️generated" in target or any(os.path.exists(target + end) for end in ("", ".ts", ".tsx", ".js", ".mjs", ".json")):
            continue
        lost.append(path)
    return lost


broken = {}
for root in roots:
    for folder, folders, files in os.walk(os.path.join(copy, root)):
        folders[:] = [name for name in folders if name not in skipped]
        for name in files:
            if name.endswith((".ts", ".tsx")) and ".test." not in name and not name.endswith(".d.ts"):
                path = os.path.join(folder, name)
                lost = missing(folder, open(path, encoding="utf8").read())
                if lost:
                    broken[os.path.relpath(path, copy)] = lost
print(len(broken), "files import missing modules")
history = collections.defaultdict(list)
for origin in os.listdir(f"{store}/origins") if broken else ():
    folder = f"{store}/origins/{origin}/segments"
    for name in os.listdir(folder) if os.path.isdir(folder) else ():
        if not name.startswith("._"):
            for line in open(f"{folder}/{name}", encoding="utf8", errors="ignore"):
                if ".ts" in line:
                    try:
                        row = json.loads(line)
                    except ValueError:
                        continue
                    if row.get("path") in broken and row.get("sha256"):
                        history[row["path"]].append((row["hlc"], row["sha256"]))
for path, lost in sorted(broken.items()):
    chosen = None
    for clock, digest in sorted(history[path], reverse=True):
        blob = f"{store}/blobs/{digest[:2]}/{digest}"
        if os.path.exists(blob):
            data = open(blob, "rb").read()
            if hashlib.sha256(data).hexdigest() == digest and not missing(os.path.dirname(os.path.join(copy, path)), data.decode("utf8")):
                chosen = clock, data
                break
    print(time.strftime("%d %T", time.localtime(int(chosen[0][:13]) / 1000)) + " " + chosen[0][21:] if chosen else "NO VERSION", path[-105:], lost[:3])
    if chosen and "--apply" in sys.argv:
        os.remove(os.path.join(copy, path))
        open(os.path.join(copy, path), "wb").write(chosen[1])
