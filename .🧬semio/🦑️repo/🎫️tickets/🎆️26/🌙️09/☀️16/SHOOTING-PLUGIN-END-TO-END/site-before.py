"""⏪️ Gives every framework TypeScript file of the build copy that contains one of the words its newest published version without them: for a change of another machine that has arrived only in part. Live stays untouched. Usage (repo root): python3 -I <this file> <copy> <word>..."""
import json, os, re, sys, time

copy, store = os.path.abspath(sys.argv[1]), "/Volumes/semio-store/v1"
word = re.compile(r"\b(?:" + "|".join(map(re.escape, sys.argv[2:])) + r")\b")
users = {}
for folder, folders, files in os.walk(os.path.join(copy, "🧰️framework")):
    folders[:] = [name for name in folders if name not in ("node_modules", "target", "🧪️tests", "🤖️generated")]
    for name in files:
        if name.endswith((".ts", ".tsx")) and word.search(open(os.path.join(folder, name), encoding="utf8", errors="ignore").read()):
            users[os.path.relpath(os.path.join(folder, name), copy)] = []
for origin in os.listdir(f"{store}/origins") if users else ():
    folder = f"{store}/origins/{origin}/segments"
    for name in os.listdir(folder) if os.path.isdir(folder) else ():
        if not name.startswith("._"):
            for line in open(f"{folder}/{name}", encoding="utf8", errors="ignore"):
                if ".ts" in line:
                    try:
                        row = json.loads(line)
                    except ValueError:
                        continue
                    if row.get("path") in users and row.get("sha256"):
                        users[row["path"]].append((row["hlc"], row["sha256"]))
for path, history in sorted(users.items()):
    for clock, digest in sorted(history, reverse=True):
        blob = f"{store}/blobs/{digest[:2]}/{digest}"
        if os.path.exists(blob):
            data = open(blob, "rb").read()
            if not word.search(data.decode("utf8", "ignore")):
                os.remove(os.path.join(copy, path))
                open(os.path.join(copy, path), "wb").write(data)
                print(time.strftime("%d %T", time.localtime(int(clock[:13]) / 1000)), clock[21:], path[-90:])
                break
    else:
        print("NO EARLIER VERSION", path)
