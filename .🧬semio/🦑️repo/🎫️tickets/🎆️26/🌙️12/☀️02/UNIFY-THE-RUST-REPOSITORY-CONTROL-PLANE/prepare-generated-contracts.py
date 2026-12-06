import json
import posixpath
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
library = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
build = library / "🏗️build"
inference = build / "🕸️graph/📥️inference"
admission = json.loads((build / "🧬️schema/🚪️admission.json").read_text())
resolution = admission["$defs"]["generatedImportResolution"]["const"]
contracts = json.loads((library / "🔣️taxonomy.json").read_text())["generatorContracts"]
outputs = {}
for contract in contracts.values():
    if contract["ownership"] != "owned":
        continue
    for output in contract.get("outputRoots", []):
        if output["inclusion"] == "ignored":
            outputs.setdefault(output["path"], []).append(output.get("producer", contract))

def answer(name):
    parts = name.split("/")
    candidates = ["/".join(parts[:end]) for end in range(len(parts), 0, -1)]
    if not posixpath.splitext(name)[1]:
        candidates.extend(name + suffix for suffix in resolution["files"])
    hits = [(path, owner) for path in candidates for owner in outputs.get(path, ())]
    if not hits:
        return None
    if len(hits) > 1:
        return "Ambiguous generated compile output producer"
    output, owner = hits[0]
    if output not in {"/".join(parts[:end]) for end in range(len(parts), 0, -1)}:
        for suffix in resolution["probes"]:
            path = name + suffix
            if path != output and (path in outputs or ((root / path).exists() and not (root / path).is_dir())):
                return "Ambiguous generated compile output resolution"
    name, task = owner["target"].rsplit(":", 1)
    manifest = root / owner["ownerPath"] / "📋️project.json"
    if not manifest.is_file():
        return None
    data = json.loads(manifest.read_text())
    if data["name"] != name or task not in data.get("targets", {}):
        return "Authored generated producer task absent"
    return output

imports = re.compile(r"""(?:\bfrom\s*|\bimport\s*\(\s*|\brequire\s*\(\s*|\bimport\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
paths = []
for source in sorted(inference.rglob("*")):
    if source.suffix not in {".ts", ".mts", ".mjs", ".js"} or "🧪️tests" in source.parts:
        continue
    paths.extend(posixpath.normpath((source.relative_to(root).parent / value).as_posix()) for value in imports.findall(source.read_text()) if "?" not in value)
for output in outputs:
    if answer(output) == output:
        paths.append(output)
expected = [answer(path) for path in paths]
Path(sys.argv[2]).write_text(json.dumps({"paths": paths, "expected": expected}, ensure_ascii=False))
print(json.dumps({"paths": len(paths), "unique": len(set(paths)), "realAuthoredProducer": sum(item is not None for item in expected), "contracts": len(contracts), "ignoredOutputPaths": len(outputs)}))
