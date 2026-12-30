import json
from pathlib import Path
import sqlite3
import tomllib

workspace = Path.cwd()
fixture = json.loads((Path(__file__).parent / "fleet-resident-cli-extracts.json").read_text())
consumer = Path(fixture["consumer"])
facade = Path(fixture["facade"]).read_text()
load = lambda file: tomllib.loads(file.read_text())
lock = {row["name"]: set(row.get("dependencies", [])) for row in load(Path("Cargo.lock"))["package"] if "source" not in row}
members = set(load(Path("Cargo.toml"))["workspace"]["members"])
consumer_edges = load(consumer)["dependencies"]
index = sqlite3.connect(":memory:")
index.execute("create table owners (alias text primary key, package text unique, directory text unique)")
for item in fixture["packages"]:
    directory = Path(item["root"]) / "📦️packages/🦀️rust"
    manifest = load(directory / "Cargo.toml")
    name = item["package"]
    assert str(directory) in members
    assert (consumer.parent / consumer_edges[name]["path"]).resolve() == workspace / directory
    assert (directory / manifest["package"]["workspace"]).resolve() == workspace
    assert (directory / manifest["lib"]["path"]).resolve() == workspace / item["root"] / "🦀️.rs"
    assert manifest["package"]["name"] == name
    assert set(manifest["dependencies"]) == lock[name] == set(item["names"])
    for dependency, binding in manifest["dependencies"].items():
        if "path" in binding:
            owner = load(directory / binding["path"] / "Cargo.toml")
            assert owner["package"]["name"] == dependency
        else:
            assert binding == {"workspace": True}
    index.execute("insert into owners values (?, ?, ?)", (item["export"], name, str(directory)))
for alias, package, _ in index.execute("select alias, package, directory from owners"):
    assert f"pub use {package.replace('-', '_')} as {alias};" in facade
    assert f"pub mod {alias};" not in facade
print("fleet and resident each have one native owner with exact Cargo bindings")
