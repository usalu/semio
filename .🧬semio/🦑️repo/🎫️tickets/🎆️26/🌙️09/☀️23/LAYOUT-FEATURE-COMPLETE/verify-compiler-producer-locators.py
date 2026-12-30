"""🔎️ Verifies that both compiler observation producers name their authored Cargo owners."""
import json
import re
import tomllib
from pathlib import Path

root = Path.cwd().resolve()
fixture = Path(__file__).with_name("compiler-producer-locators.json")
for row in json.loads(fixture.read_text(encoding="utf-8")):
    source = root / row["source"]
    text = source.read_text(encoding="utf-8")
    call = re.search(r'with_compiler_resources_v1\(\s*"([^"]+)",\s*"([^"]+)",', text)
    assert call is not None, f"{source.name} still derives its producer path from compiler remapping"
    locator, offset = call.groups()
    assert [locator, offset] == [row["source"], row["manifestDirectory"]]
    manifest = source.parent / offset / "Cargo.toml"
    definition = tomllib.loads(manifest.read_text(encoding="utf-8"))
    assert definition["package"]["name"] == row["package"], manifest
    assert (manifest.parent / definition["lib"]["path"]).resolve() == source, manifest
    print(row["package"])
