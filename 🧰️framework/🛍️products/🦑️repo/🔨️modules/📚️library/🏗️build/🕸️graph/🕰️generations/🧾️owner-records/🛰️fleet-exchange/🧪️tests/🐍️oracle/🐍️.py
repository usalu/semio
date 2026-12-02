"""Independent CPython oracle of the fleet exchange of owner records. For random worlds it writes `{keys, trees, merges, retargets}`: `keys` are head keys (SHA-256 of the canonical JSON of the domain, the kind and the fields), `trees` the fingerprint of an observed tree (identity, platform, code, digest of the environment table, per owner of the table its observed facts digest or null, the owners in code point order), `merges` the ids of the head after a producer merged its entries into an existing head (union by id, the newest `limit` by time then id, the producer's own entry winning an equal id) and `retargets` the id of an owner record that names another fragment document (the inference result follows it when it named the same document). The JavaScript implementation is compared against this file, which shares no code with it."""
import hashlib, json, random, sys

DOMAIN = "semio.owner-records.v1"
out, seed, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
rng = random.Random(seed)

def canon(value): return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
def sha(text): return hashlib.sha256(text.encode("utf-8")).hexdigest()
def hexed(tag): return sha("%s-%d" % (tag, rng.getrandbits(48)))
def code_point_key(text): return [ord(ch) for ch in text]

names = ["a", "b", "é", "🦀", "proj/x", "z-9", "Ä", "ab", "a b"]
keys, trees, merges, retargets = [], [], [], []
for _ in range(count):
    kind = rng.choice(["owner", "part"])
    fields = [hexed("identity"), rng.choice(["darwin-arm64", "linux-x64", "win32-x64"])]
    if kind == "owner": fields.append(rng.choice(names))
    else: fields += [rng.choice(["global", "facts", "frontier"]), hexed("tree")]
    keys.append({"kind": kind, "fields": fields, "key": sha(canon([DOMAIN, kind, *fields]))})

    owners = sorted(rng.sample(names, rng.randint(0, len(names))), key=code_point_key)
    facts = {name: (hexed("f") if rng.random() < 0.7 else None) for name in owners}
    identity, platform, code, table = hexed("identity"), rng.choice(["darwin-arm64", "linux-x64"]), hexed("code"), hexed("table")
    with_facts = rng.random() < 0.8
    rows = [[name, facts[name] if with_facts else None] for name in owners]
    trees.append({"identity": identity, "platform": platform, "code": code, "table": table, "names": rng.sample(owners, len(owners)), "facts": facts if with_facts else None, "tree": sha(canon([DOMAIN, "tree", identity, platform, code, table, rows]))})

    pool = [{"id": hexed("e"), "at": rng.randint(0, 6)} for _ in range(rng.randint(1, 8))]
    existing = [dict(entry) for entry in rng.sample(pool, rng.randint(0, min(3, len(pool))))]
    fresh = [dict(entry) for entry in rng.sample(pool, rng.randint(0, min(3, len(pool))))]
    for entry in fresh: entry["at"] = rng.randint(0, 6)
    by_id = {}
    for entry in existing + fresh: by_id[entry["id"]] = entry
    merged = sorted(by_id.values(), key=lambda e: (-e["at"], [-ord(ch) for ch in e["id"]]))
    limit = rng.choice([1, 2, 3, 3, 3])
    merges.append({"existing": existing, "fresh": fresh, "limit": limit, "expected": [[e["id"], e["at"]] for e in merged[:limit]]})

    name, implementation, reads = rng.choice(names), hexed("impl"), hexed("reads")
    inputs = hexed("inputs") if rng.random() < 0.7 else None
    fragment, moved = hexed("fragment"), hexed("moved")
    inference = fragment if rng.random() < 0.6 else hexed("inference")
    new_inference = moved if inference == fragment else inference
    retargets.append({"name": name, "inference": inference, "inputs": inputs, "fragment": fragment, "implementation": implementation, "readsDigest": reads, "moved": moved, "expected": {"inference": new_inference, "id": sha(canon([name, new_inference, inputs, implementation, reads]))}})
json.dump({"keys": keys, "trees": trees, "merges": merges, "retargets": retargets}, open(out, "w"), ensure_ascii=False)
