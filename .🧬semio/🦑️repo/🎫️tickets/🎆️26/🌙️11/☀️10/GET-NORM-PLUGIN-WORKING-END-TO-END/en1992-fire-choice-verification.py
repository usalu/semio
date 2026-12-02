"""🔥 Verify bilingual fire rating choices against the committed schema metadata."""

from pathlib import Path
import json
import re

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (root / "✏️editor/🏷️field-meta/🦀️.rs").read_text()
choices = re.findall(r'choice\("([^"]+)",\s*"([^"]+)",\s*"([^"]+)"\)', source)
assert choices
assert not [(v, en, de) for v, en, de in choices if v.casefold() == en.casefold() == de.casefold()]
ratings = {v: {"en": en, "de": de} for v, en, de in choices if v in {"R30", "R60", "R90", "R120"}}
assert set(ratings) == {"R30", "R60", "R90", "R120"}
for path in [root / "🧬️schema/🔣️.json", root / "🧬️schema/📸️snapshot/🔣️.json"]:
    rating = json.loads(path.read_text())["$defs"]["FireRating"]
    assert rating["enum"] == ["R30", "R60", "R90", "R120"]
    assert rating["x-semio-ui"]["options"] == ratings
registry = json.loads((root / "🧬️schema/💡️inferences/⚖️checks/🗄️registry/📚️inputs/🔣️.json").read_text())
registry_choices = [choice for row in registry["inputs"] for choice in row.get("choices", [])]
assert registry_choices
assert not [
    choice["value"] for choice in registry_choices
    if choice["value"].casefold() == choice["en"].casefold() == choice["de"].casefold()
]
print(f"Verified {len(choices)} field choices, both schemas, and {len(registry_choices)} registry choices.")
