"""🎞️ Checks the declared animation track operation against its Rust authority projection."""
import json
from pathlib import Path
import sys

ROOT = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd()
GLTF_ROOT = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations"
DOMAIN = "🎞️animation"
OPERATION = "➕️track"
AUTHORITY = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"

def document(relative):
    return json.loads((ROOT / relative).read_bytes())

def registered_operation(authority):
    return authority["mutationDomainOwners"][GLTF_ROOT][DOMAIN].get(OPERATION)

if __name__ == "__main__":
    owner = f"{GLTF_ROOT}/{DOMAIN}/{OPERATION}"
    descriptor = document(f"{owner}/🔣️.json")
    taxonomy = document(document("📋️project.json")["metadata"]["semio"]["taxonomy"])
    assert descriptor["owner"] == owner
    assert (ROOT / owner / "🦀️.rs").is_file()
    assert registered_operation(taxonomy) == descriptor["semanticKind"], "Authored taxonomy omits the animation track mutation"
    assert registered_operation(document(AUTHORITY)) == descriptor["semanticKind"], "Rust source authority omits the animation track mutation"
    print(descriptor["semanticKind"], owner)
