"""Independent CPython oracle of the environment a reader pins from a manifest: for random worlds it writes `{parts, manifest, expected}` where `manifest` holds owner rows (projects, tagged owners, other kinds) and the stored env parts WITHOUT the owner table, `expected.table` is the owner table `[name, root, native|null]` (untagged projects, sorted like the environment sorts parts) and `expected.digest` the SHA-256 of the canonical JSON of the environment (owners, packages, modules, workspaces, lock, taxonomy). `tampered` is the same manifest with one digest digit changed. Usage: oracle.py <out.json> <seed> <count>."""
import hashlib, json, random, sys

def canon(v): return json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
def key(v): return canon(v)

out, seed, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
rng = random.Random(seed); worlds = []
for w in range(count):
    n = rng.randint(1, 12); owners = {}
    for i in range(n):
        name = "p%d-%s" % (i, rng.choice(["a", "b", "é", "🦀"]))
        kind = rng.choice(["project", "project", "project", "unavailable"])
        row = {"root": "r/%s" % name, "kind": kind, "fragment": "f" * 64, "bytes": 1, "targets": {}}
        if kind == "project" and rng.random() < 0.3: row["tag"] = "test"
        if rng.random() < 0.3: row["nativeRoot"] = "n/%s" % name
        owners[name] = row
    packages = [["pk%d" % i, name] for i, name in enumerate(owners) if rng.random() < 0.5]
    modules = [["m%d" % i, name] for i, name in enumerate(owners) if rng.random() < 0.3]
    workspaces = [["Cargo.toml", hashlib.sha256(b"w").hexdigest()]] if rng.random() < 0.5 else []
    lock = hashlib.sha256(b"l").hexdigest() if rng.random() < 0.7 else None
    taxonomy = hashlib.sha256(b"t").hexdigest()
    table = [[name, row["root"], row.get("nativeRoot")] for name, row in owners.items() if row["kind"] == "project" and "tag" not in row]
    table.sort(key=key)
    parts = {"owners": table, "packages": sorted(packages, key=key), "modules": sorted(modules, key=key), "workspaces": sorted(workspaces, key=key), "lock": lock, "taxonomy": taxonomy}
    digest = hashlib.sha256(canon(parts).encode("utf-8")).hexdigest()
    stored = {k: v for k, v in parts.items() if k != "owners"}
    manifest = {"env": digest, "envParts": stored, "owners": owners}
    bad = dict(manifest); bad["env"] = ("0" if digest[0] != "0" else "1") + digest[1:]
    worlds.append({"manifest": manifest, "tampered": bad, "expected": {"table": table, "digest": digest}})
json.dump({"worlds": worlds}, open(out, "w"), ensure_ascii=False)
