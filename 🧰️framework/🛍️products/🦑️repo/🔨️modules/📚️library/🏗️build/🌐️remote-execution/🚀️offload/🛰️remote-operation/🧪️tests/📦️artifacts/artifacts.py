"""Independent oracle of `cargoWasmArtifactsV1` and `cargoPackageNameV1`: prints, for every case of the vectors, the `.wasm` files the JSON report names for the requested packages as {source, path} sorted by path (standard library only, own package id parsing)."""
import json, os, re, sys

cases = json.load(open(sys.argv[1], encoding="utf8"))["cases"]


def name_of(package_id):
    old = re.match(r"^([^ #]+) \S+ \(", package_id)
    if old:
        return old.group(1)
    source, _, fragment = package_id.rpartition("#")
    if "@" in fragment:
        return fragment.split("@", 1)[0]
    return source.rstrip("/").rsplit("/", 1)[-1]


rows = []
for case in cases:
    found = {}
    for line in case["lines"]:
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if not isinstance(message, dict) or message.get("reason") != "compiler-artifact":
            continue
        if name_of(message.get("package_id", "")) not in case["packages"]:
            continue
        for file in message.get("filenames", []):
            if file.endswith(".wasm"):
                path = "%s/%s/%s" % (case["target"], case["configuration"], os.path.basename(file))
                found.setdefault(path, {"source": file, "path": path})
    rows.append({"name": case["name"], "files": [found[key] for key in sorted(found)]})
print(json.dumps(rows, ensure_ascii=False, sort_keys=True))
