"""🐍️ Independent oracle of the serve instance vectors: owner keys by hashlib, lease admission by the jsonschema-free closed rules of the lease schema read from the schema file itself."""
import hashlib, json, pathlib, re, sys

here = pathlib.Path(__file__).parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text())
vectors = json.loads((here / "🧫️fixtures" / "🔣️.json").read_text())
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
print(json.dumps({"failures": failures}))
sys.exit(1 if failures else 0)
