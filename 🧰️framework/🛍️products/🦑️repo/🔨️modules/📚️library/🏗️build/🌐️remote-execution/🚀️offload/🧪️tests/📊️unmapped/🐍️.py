import json, re, sys

def klass(detail):
    if detail.startswith("no --remap-path-prefix covers the module directory"): return "module-dir"
    if detail.startswith("no --remap-path-prefix covers the working directory"): return "working-dir"
    if detail.startswith("source outside CARGO_MANIFEST_DIR"): return "outside-manifest"
    if detail.startswith("environment "): return "environment"
    if detail.startswith("CARGO_MANIFEST_"): return "manifest"
    return "argument"

def prefix(detail, components):
    found = re.search(r"/[^\s:,]+", detail)
    if not found: return None
    parts = [p for p in found.group(0).split("/") if p]
    return "/" + "/".join(parts[:components])

request = json.load(sys.stdin)
print(json.dumps([[klass(d), prefix(d, request["prefixComponents"])] for d in request["details"]], ensure_ascii=False))
