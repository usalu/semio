"""📬 Lists files below some folders whose peer copy differs from ours and was changed later, and with --apply takes the peer's exact bytes, keeping ours below 🗑️generated/replaced. A copy whose exact content was ever published is an outdated one and is skipped. --only checks just the listed paths, --newer asks for that much distance to our own version, so that the edit was made on top of it. Files changed on the peer in the last three minutes are left alone. Usage: fetch-stuck-edits.py <origin> --journal=<origins folder> [--apply] [--match=<regex>] [--only=<file of paths>] [--newer=<minutes>] <folder>…"""
import base64, hashlib, json, os, re, subprocess, sys, time

ticket = os.path.relpath(os.path.dirname(os.path.abspath(__file__)))
origin, apply = sys.argv[1], "--apply" in sys.argv
match = re.compile(next((a[8:] for a in sys.argv if a.startswith("--match=")), "."))
folders = [a for a in sys.argv[2:] if not a.startswith("--")]
SKIP = re.compile(r"(^|/)(target|node_modules|dist|\.git|\.cache|🗑️generated|🤖️generated|🎫️tickets|\.🧾️store)(/|$)|\.(log|tmp|swp)$|Cargo\.lock$")

def call(verb, request):
    done = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True)
    for line in done.stdout.split("\n"):
        if line.startswith('{"ok"'):
            answer = json.loads(line)
            if not answer["ok"]:
                sys.exit(f"{verb} refused: {line[:400]}")
            return answer["result"]
    sys.exit(f"{verb} gave no answer: {done.stdout[-300:]} {done.stderr[-300:]}")

journal = next((a[10:] for a in sys.argv if a.startswith("--journal=")), None)
PUT = re.compile(rb'"path":"((?:[^"\\\\]|\\\\.)*)","sha256":"([0-9a-f]{64})"')

def published(paths):
    known, names = set(), {path.encode() for path in paths}
    for folder, _, files in os.walk(journal):
        for name in files:
            if name.endswith(".jsonl"):
                with open(f"{folder}/{name}", "rb") as rows:
                    for line in rows:
                        for path, sha in PUT.findall(line):
                            if path in names:
                                known.add((path.decode(), sha.decode()))
    return known

digest = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest()
stamp = lambda seconds: time.strftime("%d %H:%M", time.localtime(seconds))
only = next((a[7:] for a in sys.argv if a.startswith("--only=")), None)
only = set(open(only, encoding="utf8").read().split("\n")) if only else None
newer = 60 * int(next((a[8:] for a in sys.argv if a.startswith("--newer=")), 0))
queue, later = sorted({os.path.dirname(path) for path in only if path}) if only else list(folders), {}
while queue:
    batch, queue = queue[:200], queue[200:]
    result = call("listing", {"dirs": batch})
    queue += result.get("rest", [])
    for row in result["rows"]:
        for name, kind, size, changed in row.get("entries") or []:
            path, seconds = f"{row['dir']}/{name}", (changed or 0) / 1000
            if SKIP.search(path):
                continue
            if kind == "d":
                if not only:
                    queue.append(path)
            elif kind == "f" and (not only or path in only) and os.path.isfile(path) and match.search(path) and os.path.getsize(path) != size and seconds > os.path.getmtime(path) + newer and time.time() - seconds > 180:
                later[path] = seconds
wanted, copies, taken = sorted(later), {}, 0
while wanted:
    batch, wanted = wanted[:16], wanted[16:]
    result = call("read", {"paths": batch})
    wanted += result.get("rest", [])
    for row in result.get("rows") or result.get("files") or []:
        encoded = row.get("base64") or row.get("bytes") or row.get("data")
        if isinstance(encoded, str):
            data = base64.b64decode(encoded)
            if not row.get("sha256") or hashlib.sha256(data).hexdigest() == row["sha256"]:
                copies[row["path"]] = data
known = published(copies)
stuck = {path: data for path, data in copies.items() if (path, hashlib.sha256(data).hexdigest()) not in known}
for path, data in sorted(stuck.items()):
    print("STUCK", origin, stamp(later[path]), len(data), "here", stamp(os.path.getmtime(path)), os.path.getsize(path), path)
    if apply:
        before = digest(path)
        kept = f"{ticket}/🗑️generated/replaced/{before[:24]}"
        os.makedirs(os.path.dirname(kept), exist_ok=True)
        with open(kept, "wb") as out:
            out.write(open(path, "rb").read())
        with open(f"{ticket}/🗑️generated/replaced/index", "a", encoding="utf8") as out:
            out.write(f"{before[:24]} {origin} {path}\n")
        with open(path, "wb") as out:
            out.write(data)
        taken += 1
print(len(later), "later there,", len(later) - len(copies), "unreadable,", len(copies) - len(stuck), "only outdated,", len(stuck), "stuck,", taken, "taken")
