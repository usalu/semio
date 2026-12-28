"""🗂️ Registers the new mutation leaves in the taxonomy's glTF domain owners (the source of the derive's authority projection). Rerunnable."""
import json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from kinds import KINDS
import re
path = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json")
text = path.read_text(encoding="utf-8")
ROOT = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations"
start = text.index(f'"{ROOT}": {{', text.index('"mutationDomainOwners"'))
depth, i = 0, text.index("{", start + len(ROOT) + 2)
opening = i
while True:
    depth += {"{": 1, "}": -1}.get(text[i], 0)
    if depth == 0: break
    i += 1
block = json.loads(text[opening:i + 1])
for k in KINDS:
    domain, operation = k["dir"].split("/")
    block.setdefault(domain, {})[operation] = re.sub(r"(?<!^)(?=[A-Z])", "-", k["variant"]).lower()
block_text = json.dumps(block, indent=2, ensure_ascii=False).replace("meshs", "meshes")
indent = text[text.rfind("\n", 0, start) + 1:start]
block_text = block_text.replace("\n", "\n" + indent)
path.write_text(text[:opening] + block_text + text[i + 1:], encoding="utf-8")
