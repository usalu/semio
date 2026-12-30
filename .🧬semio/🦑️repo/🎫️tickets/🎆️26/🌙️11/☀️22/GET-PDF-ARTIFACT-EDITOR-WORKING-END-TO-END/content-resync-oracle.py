import json
from pathlib import Path

root = Path(__file__).resolve().parent
rows = json.loads((root / "🗑️generated/content-resync/results.json").read_text())

def oracle(a, b):
    prefix = 0
    while prefix < min(len(a), len(b)) and a[prefix] == b[prefix]:
        prefix += 1
    suffix = 0
    while suffix < min(len(a), len(b)) - prefix and a[-1-suffix] == b[-1-suffix]:
        suffix += 1
    end_a, end_b = len(a) - suffix, len(b) - suffix
    i = j = prefix
    result = []
    while i < end_a or j < end_b:
        if i < end_a and j < end_b and a[i] == b[j]:
            i += 1
            j += 1
            continue
        aa, bb = a[i:min(end_a, i+515)], b[j:min(end_b, j+515)]
        candidates = []
        for x in range(min(512, len(aa)) + 1):
            for y in range(min(512-x, len(bb)) + 1):
                if x + y == 0: continue
                n = min(3, end_a-i-x, end_b-j-y)
                if n > 0 and aa[x:x+n] == bb[y:y+n]:
                    candidates.append((x+y, x, y))
        if candidates:
            _, removed, inserted = min(candidates)
        else:
            removed, inserted = end_a-i, end_b-j
        result.append({"at":i,"remove":removed,"insert":b[j:j+inserted]})
        i += removed
        j += inserted
    return result

def apply(a, splices):
    out = []
    pos = 0
    for splice in splices:
        assert splice["at"] >= pos
        out.extend(a[pos:splice["at"]])
        out.extend(splice["insert"])
        pos = splice["at"] + splice["remove"]
    return out + a[pos:]

for row in rows:
    expected = oracle(row["a"], row["b"])
    assert row["splices"] == expected, row["id"]
    assert apply(row["a"], expected) == row["b"], row["id"]
print(f"{len(rows)} bounded Python differential and reconstruction cases passed")
