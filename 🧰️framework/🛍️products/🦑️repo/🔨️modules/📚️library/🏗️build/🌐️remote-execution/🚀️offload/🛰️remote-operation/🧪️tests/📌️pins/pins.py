"""Independent oracle of `remotePinsOfV1`: prints, for every case of the vectors, the pins (path and sha256) of a request, resolving the owner of a task selector by the longest owner name that is a prefix ending before a colon or at the end."""
import hashlib, json, sys

v = json.load(open(sys.argv[1], encoding="utf8"))
files = v["files"]
owners = {o["name"]: o["manifest"] for o in json.loads(files["📋️build-owners.json"])["owners"]}
digest = lambda path: hashlib.sha256(files[path].encode("utf8")).hexdigest()
rows = []
for case in v["cases"]:
    pins = []
    if case["operation"] == "run":
        manifests = []
        for selector in case.get("task", []):
            cuts = [len(selector)] + [i for i, c in enumerate(selector) if c == ":"][::-1]
            for end in cuts:
                if end > 0 and selector[:end] in owners:
                    manifests.append(owners[selector[:end]])
                    break
        if manifests:
            pins = [{"path": "📋️build-owners.json", "sha256": digest("📋️build-owners.json")}]
            for m in manifests:
                if all(p["path"] != m for p in pins):
                    pins.append({"path": m, "sha256": digest(m)})
    if case["operation"] == "cargo build":
        named = case.get("workspace", [])
        parts = named[0].rstrip("/").split("/") if len(named) == 1 else ["..", ""]
        directory = "/".join(parts)
        if not any(part in ("", "..") for part in parts) and not directory.startswith("/"):
            wanted = [directory + "/Cargo.toml", directory + "/Cargo.lock"]
            if all(path in files for path in wanted):
                pins = [{"path": path, "sha256": digest(path)} for path in wanted]
    rows.append({"name": case["name"], "pins": pins})
print(json.dumps(rows, sort_keys=True, ensure_ascii=False))
