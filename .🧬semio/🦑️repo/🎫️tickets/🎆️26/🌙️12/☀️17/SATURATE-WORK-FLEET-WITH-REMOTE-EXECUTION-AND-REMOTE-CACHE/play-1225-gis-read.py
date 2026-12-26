import base64, hashlib, importlib.util, json, os, sys
spec = importlib.util.spec_from_file_location("c", os.path.join(os.path.dirname(os.path.abspath(__file__)), "play-1225-gis-compare.py"))
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
trees = json.load(open(sys.argv[1]))
out = sys.argv[2]
todo = sorted(p for p, v in trees["remote"].items() if v[0] == "f")
rows, size = {}, 40
while todo:
    batch, todo = todo[:size], todo[size:]
    result = c.call("read", {"paths": batch})
    for row in result["rows"]:
        if "base64" not in row:
            print("no content", json.dumps(row, ensure_ascii=False)[:300], file=sys.stderr)
        rows[row["path"]] = row
    extra = {k: v for k, v in result.items() if k not in ("rows", "notice", "version") and v}
    if extra:
        print("extra", json.dumps(extra, ensure_ascii=False)[:300], file=sys.stderr)
    todo = list(result.get("rest", [])) + todo
    print("read", len(rows), "left", len(todo), file=sys.stderr, flush=True)
    json.dump(rows, open(out, "w"), ensure_ascii=False)
for p, row in sorted(rows.items()):
    full = os.path.join(c.ROOT, p)
    if os.path.isfile(full) and row.get("sha256") and hashlib.sha256(open(full, "rb").read()).hexdigest() != row["sha256"]:
        print("DIFF", p)
print("done", len(rows))
