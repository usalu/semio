from pathlib import Path
import json

paths = [
    "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧬️schema/🔣️.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📖️texts/🔣️.json",
    "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🧬️schema/🔣️.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧬️schema/🔣️.json",
]
def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result: raise ValueError(f"duplicate key {key}")
        result[key] = value
    return result
errors = []
for path in paths:
    try: json.loads(Path(path).read_text(), object_pairs_hook=unique)
    except ValueError as error: errors.append(f"{path}: {error}")
if errors: raise SystemExit("\n".join(errors))
print(f"{len(paths)} JSON files have unique object keys")
