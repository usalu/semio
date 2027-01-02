"""🪣️ Second stage of the sieve, for the rows "joins with effect", "clashes" and "no known text before": takes apart what is not somebody's own line that live lacks. In this order: generated; nothing beyond live; only how it is imported or mounted; only comments; every line stood once at this path (taken out later, so old); every line stands on live in another file (moved, for instance when a crate was split). The rest is code of its own: a path counts once there, with its newest text. Reads only, holds only the lines in question. Usage, from the checkout root: python3 -I sieve-second-stage.py <sieved.tsv> <out.tsv> [mac…]"""
import collections, glob, hashlib, json, os, re, subprocess, sys

I, O = sys.argv[1:3]
only = set(sys.argv[3:])
S = os.path.expanduser("~/.local/share/semio/own-texts-secured/")
W = "/Users/Shared/semio-store/v1/"
squeeze = lambda x: re.sub(r"\s+", "", x)
key = lambda x: hashlib.blake2b(x.encode("utf8", "replace"), digest_size=8).digest()
IMPORT = re.compile(r"^(pub(\([^)]*\))?)?(use|mod|externcrate)|^import\b|^import[{*\"']|^#!?\[(path|allow|cfg)|^export[{*].*from[\"']|^}from[\"']|^[\"'./\w-]+[\"'],?$")
COMMENT = re.compile(r"^(//|/\*|\*|#[^!\[])")
copies = {os.path.basename(f)[:64]: f for f in glob.glob(S + "*/*") if not f.endswith(".path")}
rows = [l.rstrip("\n").split("\t") for l in open(I, encoding="utf8") if l.startswith(("3 JOINS", "3 CLASHES", "3 no known"))]
rows = [r for r in rows if not only or r[1] in only]
counts, live, left = collections.Counter(), {}, []
for r in rows:
    kind, mac, when, _, _, total, path = r
    if total not in copies or not os.path.isfile(path):
        counts["copy or path gone"] += 1
        continue
    data = open(copies[total], "rb").read()
    text = data.decode("utf8", "replace")
    if re.search(r"generated|\.lock$|snapshot\.json$", path) or b"\0" in data[:4096] or b"@generated" in data[:600] or b"DO NOT EDIT" in data[:600] or text.count("\ufffd") > 3:
        counts["generated"] += 1
        continue
    if path not in live:
        live[path] = set(map(squeeze, open(path, encoding="utf8", errors="replace").read().split("\n")))
    missing = [y for y in map(squeeze, text.split("\n")) if len(y) > 3 and y not in live[path]]
    code = [y for y in missing if not IMPORT.search(y)]
    own = [y for y in code if not COMMENT.search(y)]
    if not own:
        counts["nothing beyond live" if not missing else "only imports and mounting" if not code else "only comments"] += 1
        continue
    left.append((r, own))
del live

paths = {r[6] for r, _ in left}
versions = collections.defaultdict(set)
for f in glob.glob(W + "origins/*/segments/*.jsonl"):
    for l in open(f, encoding="utf8", errors="replace"):
        try:
            entry = json.loads(l)
        except ValueError:
            continue
        if entry.get("path") in paths and entry.get("sha256"):
            versions[entry["path"]].add(entry["sha256"])
objects = collections.defaultdict(set)
log = subprocess.Popen(["git", "-c", "core.quotepath=off", "log", "--no-renames", "--raw", "--no-abbrev", "--format=", "HEAD"], stdout=subprocess.PIPE, text=True, encoding="utf8", errors="replace")
for l in log.stdout:
    if l[:1] == ":":
        head, path = l.rstrip("\n").split("\t", 1)
        if path in paths:
            objects[path] |= {x for x in head.split(" ")[2:4] if x != "0" * 40}
cat = subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)


def stored(name):
    cat.stdin.write((name + "\n").encode())
    cat.stdin.flush()
    head = cat.stdout.readline().split()
    if len(head) < 3:
        return b""
    data = cat.stdout.read(int(head[2]))
    cat.stdout.read(1)
    return data


by_path = collections.defaultdict(list)
for r, own in left:
    by_path[r[6]].append((r, own))
fresh = []
for path, group in by_path.items():
    wanted = {y for _, own in group for y in own}
    for data in [open(f, "rb").read() for s in versions[path] for f in glob.glob(W + "blobs/" + s[:2] + "/" + s + "*")[:1]] + [stored(x) for x in objects[path]]:
        if not wanted:
            break
        wanted -= set(map(squeeze, data.decode("utf8", "replace").split("\n")))
    for r, own in group:
        mine = [y for y in own if y in wanted]
        if mine:
            fresh.append((r, mine))
        else:
            counts["every line stood here once"] += 1

asked = {key(y) for _, own in fresh for y in own if len(y) > 12}
found = set()
for path in subprocess.run(["git", "-c", "core.quotepath=off", "ls-files", "--", "*.rs", "*.ts", "*.tsx", "*.json", "*.toml", "*.py"], capture_output=True, text=True).stdout.split("\n"):
    if path and "/🎫️tickets/" not in path and os.path.isfile(path) and os.path.getsize(path) < 2 << 20:
        for l in open(path, encoding="utf8", errors="replace"):
            y = squeeze(l)
            if len(y) > 12:
                k = key(y)
                if k in asked:
                    found.add(k)
result = collections.defaultdict(list)
day = lambda w: ("13" if w[3:5] == "01" else w[3:5]) + w[:2] + w[7:]
for r, own in fresh:
    mine = [y for y in own if len(y) > 12 and key(y) not in found]
    if not mine:
        counts["every line stands in another file, or is too short to tell"] += 1
        continue
    counts["code of its own"] += 1
    result[r[6]].append((day(r[2]), r[2], r[1], r[5], len(mine), r[0][2:]))
is_test = lambda p: bool(re.search("🧪|test|fixture", p))
with open(O, "w", encoding="utf8") as out:
    for path, v in sorted(result.items(), key=lambda x: max(x[1]), reverse=True):
        _, when, mac, total, n, kind = max(v)
        out.write("\t".join((when, mac, str(n), kind, str(len({x[3] for x in v})), "test" if is_test(path) else "product", total, path)) + "\n")
print(len(rows), "rows in")
for c, n in counts.most_common():
    print("  ", n, c)
print("paths with code of their own:", len(result), "| product", sum(not is_test(p) for p in result), "| tests", sum(is_test(p) for p in result))
for a, n in collections.Counter("/".join(p.split("/")[:3]) for p in result if not is_test(p)).most_common(20):
    print("  ", n, a)
print("newest text by Mac:", collections.Counter(max(v)[2] for v in result.values()).most_common())
