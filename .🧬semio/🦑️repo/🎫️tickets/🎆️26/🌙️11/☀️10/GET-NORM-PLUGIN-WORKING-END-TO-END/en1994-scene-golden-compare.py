"""🔬 Structural comparison of the scene golden pair a test log prints: python3 en1994-scene-golden-compare.py <log>."""
import collections, json, re, sys

ESC = re.compile(r"\\(u\{([0-9a-f]+)\}|.)")
def unescape(s):
    return ESC.sub(lambda m: chr(int(m[2], 16)) if m[2] else {"n": "\n", "t": "\t", "r": "\r", "0": "\0"}.get(m[1], m[1]), s)

def walk(value, path=""):
    if isinstance(value, dict):
        for k, v in value.items():
            yield from walk(v, f"{path}.{k}")
    elif isinstance(value, list):
        for i, v in enumerate(value):
            yield from walk(v, f"{path}[{i}]")
    else:
        yield path, value

def items(value, path="", out=None):
    out = {} if out is None else out
    if isinstance(value, dict):
        for k, v in value.items():
            items(v, f"{path}.{k}", out)
    elif isinstance(value, list):
        for i, v in enumerate(value):
            data = v.get("data", v) if isinstance(v, dict) else None
            name = (data.get("entity") or {}).get("id") or data.get("id") if isinstance(data, dict) else None
            items(v, f"{path}/{name if name is not None else i}", out)
    else:
        out[path] = value
    return out

pair = {}
for line in open(sys.argv[1], encoding="utf8"):
    for key in ("  left: ", " right: "):
        if line.startswith(key):
            pair[key.strip()] = items(json.loads(unescape(line.strip()[len(key.strip()) + 2:-1])))
a, b = pair["left:"], pair["right:"]
print("leaves", len(a), len(b))
heads = [{re.split(r"\.(?:geometry|appearance|utilisation|accessible|contentHash|entity|label|layer|handles)", p.split("/", 1)[1])[0] for p in side if p.startswith(".entities/")} for side in (a, b)]
print("entities", len(heads[0]), len(heads[1]), "only left", sorted(heads[0] - heads[1]), "only right", sorted(heads[1] - heads[0]))
norm = lambda p: re.sub(r"\d+", "#", p)
for title, rows in (("only left", [p for p in a if p not in b]), ("only right", [p for p in b if p not in a])):
    print("==", title, len(rows))
    for p, n in collections.Counter(map(norm, rows)).most_common(40):
        first = next(r for r in rows if norm(r) == p)
        print(n, p[:170], "e.g.", repr((a if title == "only left" else b)[first])[:160])
changed = [p for p in a if p in b and a[p] != b[p]]
print("== changed", len(changed))
groups = collections.defaultdict(list)
for p in changed:
    groups[norm(p)].append(p)
for p, rows in sorted(groups.items(), key=lambda g: -len(g[1]))[:70]:
    print(len(rows), p[:170], "|", repr(a[rows[0]])[:130], "|", repr(b[rows[0]])[:130])
