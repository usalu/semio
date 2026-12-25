"""🧷️ Keeps compiled units of the component builds against the periodic cache collection.

keep-units.py keep SINCE_EPOCH   copies the index entries created or hit since then and hard links their objects into KEEP
keep-units.py restore            puts back entries and objects the collection has removed; never replaces anything that exists
keep-units.py prune A-B [A-B …]  drops from KEEP alone what no build used in these epoch ranges; the store is not touched
keep-units.py status             counts what is kept and what the store lacks of it
"""
import hashlib, json, os, sys

HOME = os.path.expanduser("~")
UNITS = HOME + "/.l/3f08/x/p-16c1dec9/m/u"
STORE = HOME + "/.cache/semio/cas/v1/o"
KEEP = HOME + "/.frz/energy-units"

def objects(entry):
    rows = [row["sha256"] for row in entry.get("outputs") or []]
    return rows + [entry[name] for name in ("stderr", "stdout") if isinstance(entry.get(name), str)]

def place(root, digest):
    return f"{root}/{digest[:2]}/{digest[2:]}"

def link(source, target):
    if os.path.exists(target) or not os.path.exists(source):
        return os.path.exists(target)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    try:
        os.link(source, target)
    except FileExistsError:
        pass
    return True

def entries(root):
    for shard in os.listdir(root) if os.path.isdir(root) else []:
        for key in os.listdir(f"{root}/{shard}") if os.path.isdir(f"{root}/{shard}") else []:
            for name in os.listdir(f"{root}/{shard}/{key}"):
                if name.endswith(".json"):
                    yield shard, key, name

def recent(since):
    keys = set()
    for name in ("lookups.1.jsonl", "lookups.jsonl"):
        path = f"{UNITS}/y/{name}"
        for line in open(path, errors="replace") if os.path.exists(path) else []:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("atMs", 0) >= since * 1000 and row.get("key"):
                keys.add(row["key"])
    return keys

def copy(source, target):
    if os.path.exists(target):
        return False
    os.makedirs(os.path.dirname(target), exist_ok=True)
    data = open(source, "rb").read()
    json.loads(data)
    with open(target + ".part", "wb") as out:
        out.write(data)
    os.replace(target + ".part", target)
    return True

def keep(since):
    keys, added, lacking = recent(since), 0, 0
    for shard, key, name in entries(UNITS + "/e"):
        if key not in keys and int(name.split("-")[0]) < since * 1000:
            continue
        target = f"{KEEP}/e/{shard}/{key}/{name}"
        if os.path.exists(target):
            continue
        try:
            entry = json.load(open(f"{UNITS}/e/{shard}/{key}/{name}"))
        except (OSError, ValueError):
            continue
        if all([link(place(STORE, d), place(KEEP + "/o", d)) for d in objects(entry)]):
            added += copy(f"{UNITS}/e/{shard}/{key}/{name}", target)
        else:
            lacking += 1
    print(f"kept {added} new, {lacking} incomplete")

def restore():
    back = damaged = 0
    for shard, key, name in entries(KEEP + "/e"):
        target = f"{UNITS}/e/{shard}/{key}/{name}"
        if os.path.isdir(os.path.dirname(target)) and any(row.endswith(".json") for row in os.listdir(os.path.dirname(target))):
            continue
        entry = json.load(open(f"{KEEP}/e/{shard}/{key}/{name}"))
        good = True
        for digest in objects(entry):
            source = place(KEEP + "/o", digest)
            if os.path.exists(place(STORE, digest)):
                continue
            if hashlib.sha256(open(source, "rb").read()).hexdigest() != digest:
                good, damaged = False, damaged + 1
                break
            good = link(source, place(STORE, digest)) and good
        if good and not os.path.exists(target):
            back += copy(f"{KEEP}/e/{shard}/{key}/{name}", target)
    print(f"restored {back} entries, {damaged} damaged")

def used(ranges):
    keys = set()
    for name in ("lookups.1.jsonl", "lookups.jsonl"):
        path = f"{UNITS}/y/{name}"
        for line in open(path, errors="replace") if os.path.exists(path) else []:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("key") and any(low * 1000 <= row.get("atMs", 0) <= high * 1000 for low, high in ranges):
                keys.add(row["key"])
    return keys

def prune(ranges):
    keys, needed, dropped, freed = used(ranges), set(), 0, 0
    rows = list(entries(KEEP + "/e"))
    if len(keys) < 500:
        raise SystemExit(f"only {len(keys)} keys in these ranges, nothing dropped")
    for shard, key, name in rows:
        if key in keys:
            needed.update(objects(json.load(open(f"{KEEP}/e/{shard}/{key}/{name}"))))
    for shard, key, name in rows:
        if key not in keys:
            os.unlink(f"{KEEP}/e/{shard}/{key}/{name}")
            dropped += 1
    for base, _, files in os.walk(KEEP + "/o"):
        for name in files:
            if os.path.basename(base) + name not in needed:
                freed += os.path.getsize(f"{base}/{name}")
                os.unlink(f"{base}/{name}")
    print(f"dropped {dropped} entries, {freed / 1e9:.2f} GB no longer held by us, {len(rows) - dropped} entries stay")

def status():
    total = gone = size = 0
    for shard, key, name in entries(KEEP + "/e"):
        total += 1
        gone += not os.path.exists(f"{UNITS}/e/{shard}/{key}/{name}")
    for base, _, files in os.walk(KEEP + "/o"):
        size += sum(os.path.getsize(f"{base}/{name}") for name in files)
    print(f"{total} entries kept, {gone} of them gone from the store, {size / 1e9:.2f} GB")

if __name__ == "__main__":
    {"keep": lambda: keep(float(sys.argv[2])), "restore": restore, "prune": lambda: prune([tuple(map(float, r.split("-"))) for r in sys.argv[2:]]), "status": status}[sys.argv[1]]()
