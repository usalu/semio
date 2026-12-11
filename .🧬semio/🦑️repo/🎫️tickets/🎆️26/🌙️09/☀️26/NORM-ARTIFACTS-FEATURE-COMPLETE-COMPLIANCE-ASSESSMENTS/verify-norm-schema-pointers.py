from pathlib import Path
import collections
import json
from urllib.parse import urldefrag, urljoin, unquote

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts")
bases = sorted(root.glob("*/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"))
assert len(bases)==15
files = [f for p in bases for f in [p/"🔣️.json", *p.glob("*/🔣️.json"), *p.glob("🧬️mutations/**/🧬️schema/🔣️.json")] if f.is_file()]
registry = {}
local = {}
for path in files:
    d = json.loads(path.read_text())
    local[path] = d
    if "$id" in d:
        assert d["$id"] not in registry, (path, d["$id"])
        registry[d["$id"]] = d
counts = collections.Counter()
missing = []
def checks(doc, value, path, location=()):
    if isinstance(value, list):
        for i, v in enumerate(value):
            checks(doc,v,path,(*location,i))
    if not isinstance(value, dict): return
    for k,v in value.items():
        if k != "$ref":
            checks(doc,v,path,(*location,k))
            continue
        if not isinstance(v,str): continue
        href, fragment = urldefrag(urljoin(doc.get("$id",path.resolve().as_uri()),v))
        if v.startswith("#"):
            target = doc
        else:
            target = registry.get(href)
            if target is None:
                counts["external"] += 1
                continue
        try:
            if fragment:
                assert fragment.startswith("/")
                for token in unquote(fragment).split("/")[1:]:
                    token = token.replace("~1","/").replace("~0","~")
                    target = target[int(token)] if isinstance(target,list) else target[token]
            counts["resolved"] += 1
        except (KeyError,IndexError,ValueError,TypeError,AssertionError):
            missing.append((str(path),location,v))
for path, doc in local.items():
    checks(doc,doc,path)
for path, location, ref in missing:
    print(path, "/".join(map(str,location)), ref)
print(len(local),"schemas,",counts["resolved"],"known local/peer pointers,",counts["external"],"references to other registries,",len(missing),"broken known pointers")
raise SystemExit(bool(missing))
