"""Every habitat and season file, the climate and the world file against their JSON schemas with python jsonschema."""
import json
from pathlib import Path

from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7

S = Path("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage")
read = lambda p: json.loads(p.read_text(encoding="utf-8"))
shared = [read(S / "🧬️schema" / "🔣️.json"), read(S / "🧬️schema" / "🎭️style" / "🔣️.json")]
registry = Registry().with_resources([(document["$id"], Resource.from_contents(document, default_specification=DRAFT7)) for document in shared])
vegetation = S / "🗂️catalog" / "🌳️vegetation"
for schema, files in (
    ("🌱️habitat", sorted(vegetation.glob("*/🌱️habitat/🔣️.json"))),
    ("🍂️season", sorted(vegetation.glob("*/🍂️season/🔣️.json"))),
    ("🌍️climate", [S / "🗂️catalog" / "🌍️climate" / "🔣️.json", S / "🗂️catalog" / "🗺️world" / "🔣️.json"]),
):
    validator = Draft7Validator(read(S / "🧬️schema" / schema / "🔣️.json"), registry=registry)
    invalid = [(str(f.relative_to(S)), error.message[:200]) for f in files for error in [next(iter(validator.iter_errors(read(f))), None)] if error]
    print(schema, len(files), "files,", len(invalid), "invalid", invalid[:5])
