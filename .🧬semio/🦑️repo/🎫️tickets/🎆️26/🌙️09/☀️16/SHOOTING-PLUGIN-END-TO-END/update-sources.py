"""🔄️ Brings source files to the newest version any machine published, when this replica has not applied it yet, and creates published files of the last 8 hours that are missing. It reads the complete journal of every machine: a partial one takes old versions for new ones. A file is replaced only if its bytes are an earlier published version and it was not changed here in the last 15 minutes; own edits stay. Usage: update-sources.py [--apply] [--quiet-minutes=15]"""
import collections, hashlib, json, os, sys, tempfile, time

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
store = "/Volumes/semio-store/v1"
now = time.time()
quiet = 60 * next((float(word.split("=")[1]) for word in sys.argv if word.startswith("--quiet-minutes=")), 15)
rows = collections.defaultdict(list)
for origin in os.listdir(f"{store}/origins"):
    folder = f"{store}/origins/{origin}/segments"
    if os.path.isdir(folder):
        for name in os.listdir(folder):
            if name.startswith("._"):
                continue
            with open(f"{folder}/{name}", encoding="utf8", errors="ignore") as lines:
                for line in lines:
                    if '"path":"\u270f\ufe0fs/' in line or '"path":"\U0001f9f0' in line or '"path":"\U0001f30e' in line or "\\u" in line[:400]:
                        try:
                            row = json.loads(line)
                        except ValueError:
                            continue
                        if row.get("path") and row.get("hlc"):
                            rows[row["path"]].append((row["hlc"], row["operation"], row.get("sha256"), row.get("base")))
print(len(rows), "paths in the journal")
report = collections.Counter()


def content(digest):
    data = open(f"{store}/blobs/{digest[:2]}/{digest}", "rb").read()
    assert hashlib.sha256(data).hexdigest() == digest
    return data


for path, history in sorted(rows.items()):
    if "🤖️generated" in path or path.endswith(".lock"):
        continue
    target = f"{root}/{path}"
    clock, operation, digest, _ = max(history)
    if operation != "put" or not digest or os.path.islink(target) or os.path.isdir(target):
        continue
    exists = os.path.isfile(target)
    if exists:
        if now - os.stat(target).st_mtime < quiet:
            continue
        present = hashlib.sha256(open(target, "rb").read()).hexdigest()
        if present == digest or present not in {row[2] for row in history}:
            continue
    elif clock.endswith("-g1-m21") or now - int(clock[:13]) / 1000 > 28800:
        continue
    kind = "older" if exists else "missing"
    print(kind, time.strftime("%d %T", time.localtime(int(clock[:13]) / 1000)), clock[21:], path)
    if "--apply" in sys.argv:
        try:
            data = content(digest)
        except OSError:
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        handle, temporary = tempfile.mkstemp(dir=os.path.dirname(target), prefix=".up-")
        with os.fdopen(handle, "wb") as out:
            out.write(data)
        os.chmod(temporary, os.stat(target).st_mode & 0o777 if exists else 0o644)
        os.replace(temporary, target)
    report[kind] += 1
print(dict(report))
