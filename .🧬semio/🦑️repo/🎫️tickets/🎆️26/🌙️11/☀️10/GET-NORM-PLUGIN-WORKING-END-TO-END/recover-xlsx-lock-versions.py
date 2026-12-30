from pathlib import Path
import collections
import re
import tomllib

root = Path("/Users/ueli/.l/3f08/c/f999e892214c")
paths = [Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock"), Path("🌎️hub/Cargo.lock"), Path("✏️s/Cargo.lock")]

def name(block):
    return re.search(r'^name = "([^"]+)"$', block, re.M).group(1)

def groups(blocks):
    result = collections.defaultdict(list)
    for block in blocks[1:]:
        result[name(block)].append(block)
    return result

def tuples(text):
    return collections.Counter((p["name"], p["version"], p.get("source"), p.get("checksum")) for p in tomllib.loads(text)["package"] if "source" in p)

for path in paths:
    current = path.read_text()
    sealed = (root / path).read_text()
    blocks = current.split("[[package]]")
    now, old = groups(blocks), groups(sealed.split("[[package]]"))
    affected = {n for n, rows in now.items() if len(rows) > 1}
    for n in affected:
        assert len(now[n]) == len(old[n]) and all(row == now[n][-1] for row in now[n]) and now[n][-1] == old[n][-1], (path, n)
        assert all("source = " in row for row in old[n]), (path, n)
    counts = collections.Counter()
    for i in range(1, len(blocks)):
        n = name(blocks[i])
        if n in affected:
            blocks[i] = old[n][counts[n]]
            counts[n] += 1
    result = "[[package]]".join(blocks)
    before, after, baseline = tuples(current), tuples(result), tuples(sealed)
    assert all(v == 1 for v in after.values()), path
    assert not (baseline - after), (path, "missing sealed external tuples", baseline - after)
    path.write_text(result)
    print(path, "affected groups", len(affected), "before external rows", sum(before.values()), "after", sum(after.values()),
          "sealed", sum(baseline.values()), "post additions", len(after - baseline))
