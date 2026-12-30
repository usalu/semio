from pathlib import Path
import json
import re
import sys
import tomllib

workspace = Path.cwd()
fixture = json.loads(Path(sys.argv[1]).read_text())
manifest_path = Path(fixture["manifest"])
manifest = tomllib.loads(manifest_path.read_text())
assert manifest["package"]["name"] == fixture["package"]
source = manifest_path.parent / manifest["lib"]["path"]
text = source.read_text()
assert not re.search(r"^\s*use\s+super::", text, re.M), "standalone graph reset escapes its crate root"
assert f'use {fixture["launcherImport"]} as version;' in text
assert "version::observe_cancellation()?" in text
assert "pub fn with_store" in text
assert f"pub use {fixture['package'].replace('-', '_')} as graph_reset;" in Path(fixture["facade"]).read_text()
print("graph reset uses the standalone launcher and preserves its graph-store entry")
