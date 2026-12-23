"""🧵️ Regenerates the sealed CAD catalog projection golden, its live bindings and the figures that pin them from the live model-definition assets.
Mirrors `semanticPathProjectionAuthority` (`📚️library/🔍️discovery/🪞️path-projection/🟦️.ts`); the library suite `artifact-example-model-catalog` checks the result against it.
Kept mappings keep their frozen source name, deleted carriers drop theirs, new carriers get one derived from the live file. `--write` applies, without it only reports."""
import collections, hashlib, json, pathlib, re, sys, unicodedata

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").exists())
LIBRARY = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests"
GOLDEN = LIBRARY / "🧫️fixtures/📐️cad-draw-path-projection/🔣️.json"
BINDINGS = LIBRARY / "🧫️fixtures/🧫️cad-draw-live-bindings/🔣️.json"
REGISTRATION = LIBRARY / "🧫️fixtures/❄️frozen-coordinate-evidence/🔣️.json"
SUITE = LIBRARY / "🔬️workspace-contract/🎨️artifact-path-projection/🟢️artifact-example-model-catalog/🟦️.ts"
MANIFEST = "🔣️modelDefinition.json"
KIND = "🔣️"

golden = json.loads(GOLDEN.read_text(encoding="utf8"))
bindings = json.loads(BINDINGS.read_text(encoding="utf8"))
projection = next(p for p in golden["projections"] if p["contractId"] == bindings["projection"])
source_root, destination_root = projection["sourceRoot"], projection["destinationRoot"]
catalog = projection["modelCatalog"]
rules = {rule["sourceDirectoryName"]: rule for rule in catalog["categoryRules"]}
live_root = ROOT / source_root
live = sorted(p.relative_to(live_root).as_posix() for p in live_root.rglob("*.json"))
frozen = {b["live"][len(source_root) + 1:]: projection["mappings"][b["mapping"]]["sourcePath"][len(source_root) + 1:] for b in bindings["bindings"]}
specs = {path: json.loads((live_root / path).read_text(encoding="utf8")) for path in live}


def stem(name):
    return re.sub(r"^[^\w]+", "", name.removesuffix(".json"), flags=re.UNICODE)


model_directory = {}
for path in live:
    parts = path.split("/")
    if parts[1] == MANIFEST:
        identity = specs[path]["id"]
        model_directory[parts[0]] = next(m["directoryName"] for m in catalog["models"] if m["id"] == identity)


def source_name(path):
    if path in frozen:
        return frozen[path]
    parts = path.split("/")
    model, category = model_directory[parts[0]], parts[1]
    rule = rules[category]
    if rule["sourceShape"] == "nested-fixed-json":
        assert len(parts) == 4 and parts[3] == rule["fixedSourceFilename"], path
        return "/".join([model, category, parts[2], parts[3]])
    assert len(parts) == 3, path
    name = stem(parts[2])
    if not name or re.search(r"-[0-9a-f]{6}$", name):
        name = specs[path]["id"].split(".")[-1]
    return f"{model}/{category}/{KIND}{name}.json"


def destination_name(source):
    parts = source.split("/")
    if parts[1] == MANIFEST:
        return f"{parts[0]}/{KIND}.json"
    rule = rules[parts[1]]
    if rule["sourceShape"] == "nested-fixed-json":
        return "/".join([*parts[:3], f"{KIND}.json"])
    return f"{parts[0]}/{parts[1]}/{rule['memberEmoji']}{stem(parts[2])}/{KIND}.json"


problems, identities, rows = [], set(), []
for path in live:
    source = source_name(path)
    parts = source.split("/")
    spec = specs[path]
    expected = catalog["modelManifestSchema"] if parts[1] == MANIFEST else rules[parts[1]]["manifestSchema"]
    if spec.get("schema") != expected or spec.get("version") != catalog["requiredVersion"] or not spec.get("id"):
        problems.append(f"{path}: schema {spec.get('schema')} version {spec.get('version')}, expected {expected} {catalog['requiredVersion']}")
    identity = (parts[0], parts[1], spec.get("id"))
    if identity in identities:
        problems.append(f"{path}: duplicate identity {identity}")
    identities.add(identity)
    if path != unicodedata.normalize("NFC", path) or "\ufe0e" in path:
        problems.append(f"{path}: not NFC or contains VS15")
    rows.append((f"{source_root}/{source}", f"{destination_root}/{destination_name(source)}", f"{source_root}/{path}"))

rows.sort(key=lambda row: row[0].encode())
folded = collections.Counter(destination.casefold() for _, destination, _ in rows)
problems += [f"destination collision: {d}" for d, n in folded.items() if n > 1]
problems += [f"source collision: {s}" for s, n in collections.Counter(s for s, _, _ in rows).items() if n > 1]
directories = {destination_root}
for _, destination, _ in rows:
    parent = destination.rsplit("/", 1)[0]
    while len(parent) > len(destination_root):
        directories.add(parent)
        parent = parent.rsplit("/", 1)[0]
units = lambda text: len(text.encode("utf-16-le")) // 2
longest = max(units(path) for path in [*directories, *(d for _, d, _ in rows)])
digest = hashlib.sha256("\n".join(f"{s}\0{d}" for s, d, _ in rows).encode()).hexdigest()
counts = collections.Counter(source.split("/")[len(source_root.split("/")) + 1] for source, _, _ in rows)
models = len(model_directory)
before = {m["sourcePath"] for m in projection["mappings"]}
after = {s for s, _, _ in rows}
report = {"files": len(rows), "kept": len(before & after), "dropped": len(before - after), "added": len(after - before), "directories": len(directories), "nodes": len(directories) + len(rows), "longest": longest, "digest": digest}
print(json.dumps(report))
print({name: counts[name] for name in rules})
for problem in problems:
    print("PROBLEM", problem)
if problems or "--write" not in sys.argv:
    sys.exit(1 if problems else 0)

previous = {"digest": projection["mappingDigest"], "files": projection["sourceFileCount"], "directories": projection["destinationDirectoryCount"], "nodes": projection["destinationNodeCount"], "longest": projection["maxPathUtf16Units"], "members": sum(rule["count"] for rule in catalog["categoryRules"])}
text = GOLDEN.read_text(encoding="utf8")
start = text.index('"contractId": "artifact-example-model-catalog-v1"')
end = text.index('"contractId": "artifact-editor-command-bundle-v1"')
block = text[start:end]


def replace(pattern, value, subject, count=1):
    result, found = re.subn(pattern, lambda m: m.group(1) + value + m.group(2), subject)
    assert found == count, (pattern, found)
    return result


for key, value in (("sourceFileCount", len(rows)), ("destinationDirectoryCount", len(directories)), ("destinationNodeCount", len(directories) + len(rows)), ("maxPathUtf16Units", longest)):
    block = replace(rf'("{key}": )\d+()', str(value), block)
block = replace(r'("mappingDigest": ")[0-9a-f]+(")', digest, block)
for name in rules:
    block = replace(rf'("sourceDirectoryName": "{name}",[^{{}}]*?"count": )\d+()', str(counts[name]), block)
head = block.index('"mappings": [')
tail = block.rindex("]") + 1
dumps = lambda value: json.dumps(value, ensure_ascii=False)
block = block[:head] + '"mappings": [\n' + ",\n".join(f'        {{\n          "sourcePath": {dumps(s)},\n          "destinationPath": {dumps(d)}\n        }}' for s, d, _ in rows) + "\n      ]" + block[tail:]
text = text[:start] + block + text[end:]
json.loads(text)
GOLDEN.write_text(text, encoding="utf8")

header = BINDINGS.read_text(encoding="utf8").split('"bindings": [')[0]
BINDINGS.write_text(header + '"bindings": [\n' + ",\n".join(f'    {{ "mapping": {i}, "live": {dumps(path)} }}' for i, (_, _, path) in enumerate(rows)) + "\n  ]\n}\n", encoding="utf8")

suite = SUITE.read_text(encoding="utf8")
suite = replace(r'(result\.mappingDigest\)\.toBe\(")' + previous["digest"] + r'("\))', digest, suite)
for name, old, new in (("destinationDirectoryCount", previous["directories"], len(directories)), ("destinationNodeCount", previous["nodes"], len(directories) + len(rows)), ("maxPathUtf16Units", previous["longest"], longest)):
    suite = replace(rf'(result\.{name}\)\.toBe\(){old}(\))', str(new), suite)
suite = replace(rf'(toBe\(){previous["members"]}(\);\n  \}}\);)', str(len(rows) - models), suite)
suite = replace(rf'(expect\((?:nodes|paths)\)\.toHaveLength\(){previous["files"]}(\))', str(len(rows)), suite, 2)
SUITE.write_text(suite, encoding="utf8")

registration = REGISTRATION.read_text(encoding="utf8")
total = sum(1 + len(p["mappings"]) for p in json.loads(text)["projections"])
registration = replace(r'("sha256": ")[0-9a-f]{64}(")', hashlib.sha256(GOLDEN.read_bytes()).hexdigest(), registration)
registration = replace(r'("coordinateCounts": \{ "source": )\d+()', str(total), registration)
registration = replace(r'("destination": )(?=\d+ \})\d+()', str(total), registration)
REGISTRATION.write_text(registration, encoding="utf8")
print("written")
