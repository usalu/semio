import json
from pathlib import Path
import sqlite3
import sys
import tomllib

workspace = Path.cwd()
fixture = json.loads((Path(__file__).parent / "admission-package.json").read_text())
package = fixture["package"]
manifest_path = Path(package["root"]) / "📦️packages/🦀️rust/Cargo.toml"
consumer = Path(fixture["consumer"])
read_toml = lambda path: tomllib.loads(path.read_text())
assert manifest_path.is_file(), f"Missing admitted package: {manifest_path}"
manifest = read_toml(manifest_path)
assert manifest["package"]["name"] == package["name"]
assert (manifest_path.parent / manifest["package"]["workspace"]).resolve() == workspace
assert (manifest_path.parent / manifest["lib"]["path"]).resolve() == workspace / package["root"] / package["lib"]
assert str(manifest_path.parent) in read_toml(Path("Cargo.toml"))["workspace"]["members"]
consumer_manifest = read_toml(consumer)
assert (consumer.parent / consumer_manifest["dependencies"][package["name"]]["path"]).resolve() == workspace / manifest_path.parent
dependencies = manifest["dependencies"]
database = sqlite3.connect(":memory:")
database.execute("create table owners (name text primary key, path text not null)")
database.executemany("insert into owners values (?, ?)", fixture["bindings"].items())
for name, root in database.execute("select name, path from owners order by name"):
    target = (manifest_path.parent / dependencies[name]["path"]).resolve()
    assert target == workspace / root / "📦️packages/🦀️rust", (name, target)
    assert read_toml(target / "Cargo.toml")["package"]["name"] == name
expected = set(fixture["bindings"]) | set(fixture["directDependencies"])
assert set(dependencies) == expected
match = [p for p in read_toml(Path("Cargo.lock"))["package"] if p["name"] == package["name"]]
assert len(match) == 1 and set(match[0]["dependencies"]) == expected
for source in (workspace / package["root"]).rglob("*.rs"):
    assert "crate::repo_cli" not in source.read_text(), source
reinstall = workspace / package["root"] / "🔁️reinstall/🦀️.rs"
reinstall_tests = reinstall.read_text().split("mod tests {", 1)[1]
assert "use super::{flight::Record, version};" in reinstall_tests
print("admission workspace, direct consumer, lock and seven package-owner bindings agree")
