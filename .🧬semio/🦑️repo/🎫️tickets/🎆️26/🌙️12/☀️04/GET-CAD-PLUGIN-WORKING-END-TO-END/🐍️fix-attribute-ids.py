"""Namespaces every spatial.attribute id with its owning model definition (`<modelDefinitionId>.<name>`), so the global TS lookup `loadAttributeDefinition(id)` can no longer be shadowed by a twin definition in another model definition."""
import json, glob, re, os
BASE = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"
owners = {}
for m in glob.glob(BASE + "/*/🔣️modelDefinition.json"):
    owners[os.path.dirname(m)] = json.load(open(m, encoding="utf-8"))["id"]
ren = {}
for p in sorted(glob.glob(BASE + "/*/🏷️attributeDefinitions/*.json")):
    s = open(p, encoding="utf-8").read(); d = json.loads(s)
    owner = owners[os.path.dirname(os.path.dirname(p))]
    new = f'{owner}.{d["id"].rsplit(".", 1)[1]}'
    ren.setdefault(d["id"], {})[owner] = new
    open(p, "w", encoding="utf-8").write(s.replace(f'"id": "{d["id"]}"', f'"id": "{new}"', 1))
print(json.dumps(ren, indent=1))
