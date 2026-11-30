"""Independent CPython oracle of the facts digest of owners in a fact index: row digest = sha256 of the canonical JSON of [kind, path, fact], owner digest = sha256 of the canonical JSON of the sorted unique row digests of the classes the owner is in. Usage: oracle.py <out.json> <seed> <worlds>."""
import hashlib, json, random, sys

def canon(v): return json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
def sha(t): return hashlib.sha256(t.encode("utf-8")).hexdigest()

def world(rng):
    owners = ["o%d-%s" % (i, "".join(rng.choice("abç/-") for _ in range(rng.randint(0, 3)))) for i in range(rng.randint(2, 12))]
    owners = sorted(set(owners))
    kinds = ["digest", "exists", "file", "readdir"]
    rows = [{"kind": rng.choice(kinds), "path": "p/%d/%s" % (i, rng.choice(["a", "b", "ü"])), "fact": rng.choice([None, 1, "x", {"b": 2, "a": [i, None]}, {"size": i, "sha256": "ab" * 4}])} for i in range(rng.randint(1, 25))]
    classes = []
    for _ in range(rng.randint(1, 8)):
        classes.append({"r": sorted(rng.sample(range(len(rows)), rng.randint(0, min(6, len(rows))))), "o": sorted(rng.sample(range(len(owners)), rng.randint(1, len(owners))))})
    names = rng.sample(owners, rng.randint(1, len(owners))) + ["not-in-index"]
    expected = {}
    for i, name in enumerate(owners):
        if name not in names: continue
        hashes = set()
        for cls in classes:
            if i in cls["o"]:
                for r in cls["r"]: hashes.add(sha(canon([rows[r]["kind"], rows[r]["path"], rows[r]["fact"]])))
        expected[name] = sha(canon(sorted(hashes)))
    return {"index": {"owners": owners, "rows": rows, "classes": classes}, "names": names, "expected": expected}

if __name__ == "__main__":
    rng = random.Random(int(sys.argv[2]))
    json.dump({"worlds": [world(rng) for _ in range(int(sys.argv[3]))]}, open(sys.argv[1], "w"), ensure_ascii=False)
