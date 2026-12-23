"""🔀 Three-way merges a file that a peer published from an older base: finds the published version closest to the peer's as base and prints or applies the merge. Usage: merge-overtaken.py <path> <file with our version> [--apply] [--ours]; --ours resolves conflicting lines with our version."""
import difflib, hashlib, json, os, re, subprocess, sys, tempfile

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
store = "/Volumes/semio-store/v1"
path, mine = sys.argv[1], sys.argv[2]


def blob(digest):
    for candidate in (f"{store}/blobs/{digest[:2]}/{digest}", f"{store}/cas/{digest[:2]}/{digest}", f"{store}/blobs/{digest}"):
        if os.path.isfile(candidate):
            data = open(candidate, "rb").read()
            if hashlib.sha256(data).hexdigest() == digest:
                return data
    return None


digests = []
for origin in os.listdir(f"{store}/origins"):
    folder = f"{store}/origins/{origin}/segments"
    if not os.path.isdir(folder):
        continue
    for name in os.listdir(folder):
        if name.startswith("._"):
            continue
        for line in open(f"{folder}/{name}", encoding="utf8", errors="ignore"):
            if path in line:
                row = json.loads(line)
                if row["path"] == path:
                    digests += [(row["hlc"], digest) for digest in (row.get("sha256"), row.get("base")) if digest]
theirs = open(f"{root}/{path}", encoding="utf8").read()
current = hashlib.sha256(theirs.encode()).hexdigest()
own = hashlib.sha256(open(mine, "rb").read()).hexdigest()
best = None
for clock, digest in sorted(set(digests)):
    data = blob(digest) if digest not in (current, own) else None
    if data is None:
        continue
    text = data.decode()
    changed = sum(1 for line in difflib.unified_diff(text.splitlines(), theirs.splitlines(), n=0) if line[:1] in "+-")
    print(clock, digest[:12], "distance", changed)
    if best is None or changed <= best[0]:
        best = (changed, digest, text)
print("base", best[1][:12], best[0])
with tempfile.NamedTemporaryFile("w", suffix=".base", encoding="utf8") as base:
    base.write(best[2])
    base.flush()
    merged = subprocess.run(["git", "merge-file", "-p", "--ours" if "--ours" in sys.argv else "--diff3", mine, base.name, f"{root}/{path}"], capture_output=True, text=True)
print("conflicts", merged.returncode)
if "--apply" in sys.argv and merged.returncode == 0:
    open(f"{root}/{path}", "w", encoding="utf8").write(merged.stdout)
elif merged.returncode:
    print(*re.findall(r"<<<<<<<.*?>>>>>>>[^\n]*", merged.stdout, re.S), sep="\n\n")
