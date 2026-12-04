import hashlib, json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = {}
for edit in fixture["edits"]:
    per_count = {}
    for owners in range(3, 11):
        names = ["owner-%d" % index for index in range(owners)]
        reads = lambda patterns, name: {pattern.replace("{owner}", name) for pattern in patterns}
        per_count[str(owners)] = {
            "observed": [name for name in names if edit["path"] in reads(fixture["admissionReads"], name)],
            "inferred": [name for name in names if edit["path"] in reads(fixture["inferenceReads"], name)],
        }
    out[edit["id"]] = per_count
workspace, source = fixture["roots"]["workspace"], fixture["roots"]["source"]
out["roots"] = {"bound": {"workspace": workspace, "project": source}, "live": {"workspace": workspace, "project": workspace}}
canonical = json.dumps(fixture["scopes"]["selection"], separators=(",", ":"), ensure_ascii=False)
out["scopes"] = [hashlib.sha256((canonical + ("" if source is None else "\u0000" + source)).encode("utf-8")).hexdigest() for source in fixture["scopes"]["sources"]]
print(json.dumps(out))
