"""🐍️ Independent oracle of the serve instance vectors: owner keys by hashlib, lease admission by the jsonschema-free closed rules of the lease schema read from the schema file itself."""
import hashlib, json, pathlib, re, sys

here = pathlib.Path(__file__).parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
vectors = json.loads((here / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
lease = schema["definitions"]["Lease"]
length = schema["definitions"]["Policy"]["const"]["ownerKeyLength"]

def admitted(value):
    if not isinstance(value, dict) or set(value) - set(lease["properties"]) or set(lease["required"]) - set(value):
        return False
    for name, rule in lease["properties"].items():
        item = value[name]
        if "const" in rule and item != rule["const"]: return False
        if "enum" in rule and item not in rule["enum"]: return False
        if rule.get("type") == "string" and not (isinstance(item, str) and rule.get("minLength", 0) <= len(item) <= rule.get("maxLength", 10**9) and re.search(rule.get("pattern", ""), item)): return False
        if rule.get("type") == "integer" and not (isinstance(item, int) and not isinstance(item, bool) and rule.get("minimum", -10**18) <= item <= rule.get("maximum", 10**18)): return False
    return True

failures = [row["owner"] for row in vectors["ownerKeys"] if hashlib.sha256(row["owner"].encode()).hexdigest()[:length] != row["key"]]
failures += [row["name"] for row in vectors["leases"] if admitted(row["value"]) != row["admitted"]]
isolation = vectors["isolation"]
rebuilt = next(row for row in isolation["components"] if row["pluginId"] == isolation["rebuilt"])

def digest(files):
    result = hashlib.sha256()
    for name, content in sorted(files.items()):
        data = content.encode()
        result.update((json.dumps([name, len(data)], ensure_ascii=False, separators=(",", ":")) + "\n").encode())
        result.update(data)
    return result.hexdigest()

core = vectors["coreOnlyRebuild"]
identity = {phase: digest({"🌉️bridge.js": rebuilt["before"], core["file"]: core[phase]}) for phase in ("before", "after")}
policy = schema["definitions"]["DataPolicy"]["const"]
data_paths = {}
for row in vectors["dataPaths"]:
    key = hashlib.sha256(json.dumps([row["owner"], row["variant"], row["profile"]], ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()[:policy["identityLength"]]
    path_type = pathlib.PureWindowsPath if row["platform"] == "win32" else pathlib.PurePosixPath
    data_paths[row["name"]] = str(path_type(row["root"]) / policy["directory"] / key)
print(json.dumps({"failures": failures, "coreDigests": identity, "bridgeRebuildDigest": digest({"🌉️bridge.js": rebuilt["after"]}), "dataPaths": data_paths}))
sys.exit(1 if failures else 0)
