"""🔍️ Lists every leaf path where two JSON documents differ: `python3 jsondiff.py <a> <b> [limit]`."""
import json, sys


def walk(a, b, path, out):
    """🪜️ Collects the differing leaf paths of two parsed values."""
    if type(a) is not type(b): out.append((path, a, b))
    elif isinstance(a, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a or k not in b: out.append((f"{path}.{k}", a.get(k, "<absent>"), b.get(k, "<absent>")))
            else: walk(a[k], b[k], f"{path}.{k}", out)
    elif isinstance(a, list):
        if len(a) != len(b): out.append((f"{path}[len]", len(a), len(b)))
        for i, (x, y) in enumerate(zip(a, b)): walk(x, y, f"{path}[{i}]", out)
    elif a != b: out.append((path, a, b))


out = []
walk(json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), "", out)
print(len(out), "differences")
for path, a, b in out[: int(sys.argv[3]) if len(sys.argv) > 3 else 60]: print(path, "|", json.dumps(a, ensure_ascii=False)[:160], "|", json.dumps(b, ensure_ascii=False)[:160])
