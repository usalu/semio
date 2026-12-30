"""🧪 Checks that Norm's existing Hub workspace members and their declared edges are locked."""
import json
from pathlib import Path
import tomllib

hub = Path("🌎️hub").resolve()
fixture = json.loads((Path(__file__).parent / "fixtures/hub-norm-workspace.json").read_text())
workspace = tomllib.loads((hub / "Cargo.toml").read_text())["workspace"]
rows = tomllib.loads((hub / "Cargo.lock").read_text())["package"]
locked = {row["name"]: row for row in rows if "source" not in row}
members = {}
for path in workspace["members"]:
    if not path.startswith("🧩️compositions/📕️norm/"):
        continue
    package = tomllib.loads((hub / path / "Cargo.toml").read_text())["package"]
    assert (hub / path / package["workspace"]).resolve() == hub
    members[package["name"]] = path

for name in fixture["inherited"]:
    assert workspace["dependencies"].get(name) == {"path": members[name]}, name

for name in fixture["members"]:
    assert name in locked, name
    manifest = tomllib.loads((hub / members[name] / "Cargo.toml").read_text())
    sections = [manifest, *manifest.get("target", {}).values()]
    edges = {
        spec.get("package", dep) if isinstance(spec, dict) else dep
        for section in sections
        for category in ("dependencies", "dev-dependencies", "build-dependencies")
        for dep, spec in section.get(category, {}).items()
    }
    assert edges == {edge.split(" ", 1)[0] for edge in locked[name].get("dependencies", ())}, name

print(f'{len(fixture["inherited"])} Hub declarations and {len(fixture["members"])} Norm lock rows match the authored members')
