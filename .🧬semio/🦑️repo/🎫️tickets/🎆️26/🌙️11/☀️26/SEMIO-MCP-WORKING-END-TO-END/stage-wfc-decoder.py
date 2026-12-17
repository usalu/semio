#!/usr/bin/env python3
"""🧾️ Place the WFC probe manifest and its Cargo.lock in the generated directory."""

import json
from pathlib import Path
import re
import tomllib


ticket = Path(__file__).resolve().parent
source = ticket / "wfc-decoder" / "Cargo.toml"
generated = ticket / "🗑️generated" / "wd" / "Cargo.toml"
manifest = source.read_text(encoding="utf-8")
absolute = re.sub(
    r'\bpath = "([^"]+)"',
    lambda match: "path = " + json.dumps(str((source.parent / match[1]).resolve(strict=True)), ensure_ascii=False),
    manifest,
)
declared = tomllib.loads(manifest)
staged = tomllib.loads(absolute)
assert declared["package"] == staged["package"]
assert all(Path(target["path"]).is_file() for target in staged["bin"])
assert all((Path(dependency["path"]) / "Cargo.toml").is_file()
           for dependency in staged["dependencies"].values() if isinstance(dependency, dict))
generated.parent.mkdir(parents=True, exist_ok=True)
generated.write_text(absolute, encoding="utf-8")
print(generated)
