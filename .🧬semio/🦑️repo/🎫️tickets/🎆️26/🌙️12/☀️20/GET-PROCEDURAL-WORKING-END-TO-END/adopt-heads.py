"""⏩️ Takes the newest published version of every pinned file (or shows it), so a rollback ends once the author's change is complete.

Usage: python3 -I adopt-heads.py <repository root> [apply]
"""
import collections, glob, hashlib, json, os, sys

root, ticket = sys.argv[1], os.path.dirname(os.path.abspath(__file__))
os.chdir(root)
store = json.load(open(".cache/f/machine.json", encoding="utf8"))["storeRoot"] + "/v1/"
pins = json.load(open(os.path.join(ticket, "restore-draw.json"), encoding="utf8"))
roots = tuple({"✏️s/🔌️plugins/🖍️draw/", *(os.path.dirname(path) + "/" for path in pins)})
marks = [form for name in roots for form in (name.encode(), json.dumps(name)[1:-1].encode())]
heads = {}
for segment in glob.glob(store + "origins/*/segments/*.jsonl"):
    for line in open(segment, "rb"):
        if not any(mark in line for mark in marks):
            continue
        try:
            event = json.loads(line)
        except ValueError:
            continue
        path = event.get("path", "")
        if path.startswith(roots) and (path not in heads or event["hlc"] > heads[path][0]):
            heads[path] = (event["hlc"], event["operation"], event.get("sha256"))
count = collections.Counter()
for path, (hlc, operation, digest) in sorted(heads.items()):
    present = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None
    if operation == "put" and digest and present != digest:
        blob = store + "blobs/" + digest[:2] + "/" + digest
        data = open(blob, "rb").read() if os.path.exists(blob) else None
        good = data is not None and hashlib.sha256(data).hexdigest() == digest
        kind = ("pinned" if path in pins else "differs" if present else "absent") + ("" if good else " NO BLOB")
        if good and path in pins and sys.argv[2:] == ["apply"]:
            open(path, "wb").write(data)
            kind = "adopted"
        count[kind] += 1
        print(kind, hlc[-24:], path)
    elif operation != "put" and present:
        count["deleted there, here still"] += 1
        print("deleted there, here still", path)
print(dict(count), len(heads), "paths")
