import json
import os
from pathlib import Path
import tomllib

root = Path.cwd()
policy_path = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"
policy = json.loads(policy_path.read_text(encoding="utf-8"))
skipped = {*policy["generatedDirectories"], ".🧬semio", "temp"}
parsed = 0
errors = []
for directory, children, files in os.walk(root):
    children[:] = [name for name in children if name not in skipped]
    if "Cargo.toml" not in files:
        continue
    manifest = Path(directory) / "Cargo.toml"
    if manifest.is_symlink():
        continue
    try:
        with manifest.open("rb") as stream:
            tomllib.load(stream)
    except (OSError, ValueError) as error:
        errors.append((manifest.relative_to(root).as_posix(), str(error)))
    parsed += 1
print(json.dumps({"manifests": parsed, "errors": errors}, ensure_ascii=False))
raise SystemExit(bool(errors))
