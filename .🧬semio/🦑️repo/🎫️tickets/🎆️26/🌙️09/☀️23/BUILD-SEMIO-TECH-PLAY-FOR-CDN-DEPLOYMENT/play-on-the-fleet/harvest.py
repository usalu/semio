"""🧺 Takes the result of each finished piece of play into one table and frees the hub's disk: notes size, size after gzip, sum, machine, seconds and counters, then keeps the .wasm only compressed (`.wasm.gz`, read back before the plain one goes), removes the log copy and leaves `measured.json` there. The cache drops the parts of this source, so the file at home is the one that lasts. Touches only folders `<job>-out` of pieces named in the pieces file. Usage: python3 -I harvest.py <pieces.jsonl> <folder of the pool> <table.jsonl> [--minutes=600] [--once]"""
import gzip, hashlib, json, os, re, sys, time, zlib

pieces, pool, table = [word for word in sys.argv[1:] if not word.startswith("--")]
minutes = float(next((word[10:] for word in sys.argv if word.startswith("--minutes=")), 600))
store = os.path.dirname(os.path.dirname(os.path.abspath(pool)))
rows = lambda path: [json.loads(line) for line in open(path, encoding="utf8") if line.strip()] if os.path.exists(path) else []


def measure(path):
    data = open(path, "rb").read()
    return {"file": os.path.basename(path), "bytes": len(data), "gzip": len(zlib.compress(data, 6)), "sha256": hashlib.sha256(data).hexdigest()}


end = time.time() + 60 * minutes
while time.time() < end:
    known = {piece["id"]: piece["packages"] for piece in rows(pieces) if piece["id"].startswith("play-")}
    noted = {row["job"] for row in rows(table)}
    for row in rows(os.path.join(pool, "pool-taken.jsonl")):
        piece = re.sub(r"-r\d+$", "", row["id"])
        if row["state"] != "done" or piece not in known or row["job"] in noted:
            continue
        result = next((one for one in rows(os.path.join(pool, f"queue-{row['by']}.results.jsonl")) if one["id"] == row["job"]), None)
        if result is None:
            continue
        out, files = os.path.join(store, row["job"] + "-out"), []
        if row["exit"] == 0:
            for base, _, names in os.walk(out):
                files += [measure(os.path.join(base, name)) for name in sorted(names) if name.endswith((".wasm", ".json", ".semio")) and name != "measured.json"]
        units = json.loads(result.get("units") or "{}")
        line = {"piece": piece, "packages": known[piece], "job": row["job"], "machine": row["by"], "from": result.get("from"), "to": result.get("to"), "seconds": result.get("seconds"), "exit": row["exit"], "compiled": units.get("build.units.compiled", 0), "shared": units.get("build.units.restored.fleet", 0), "own": units.get("build.units.restored.local", 0), "red": result.get("red"), "files": files}
        with open(table, "a", encoding="utf8") as file:
            file.write(json.dumps(line, ensure_ascii=False) + "\n")
        noted.add(row["job"])
        if files:
            json.dump(line, open(os.path.join(out, "measured.json"), "w", encoding="utf8"), ensure_ascii=False)
            for base, _, names in os.walk(out):
                for name in names:
                    path = os.path.join(base, name)
                    if name.endswith(".wasm"):
                        with open(path, "rb") as source, gzip.GzipFile(path + ".gz", "wb", 6, mtime=0) as packed:
                            packed.write(source.read())
                        kept = hashlib.sha256(gzip.open(path + ".gz").read()).hexdigest()
                        if kept != next(one["sha256"] for one in files if one["file"] == name):
                            sys.exit(f"{path}.gz does not hold the same bytes; the plain file stays")
                    if name.endswith(".wasm") or name == "cargo.log":
                        os.remove(path)
        print(time.strftime("%T"), piece, row["by"], "exit", row["exit"], result.get("seconds"), "s", *[f"{one['file'][:50]} {one['bytes'] / 1e6:.1f} MB, gzip {one['gzip'] / 1e6:.1f}" for one in files if one["file"].endswith(".wasm")], file=sys.stderr, flush=True)
    if "--once" in sys.argv:
        break
    time.sleep(180)
