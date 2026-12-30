from json import dumps, loads
from pathlib import Path
from tomllib import loads as parse_toml

workspace = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf")
standard = workspace / "🏅️standards/🔖️2.0/🪆️subsets/♾️any"
io = standard / "🚪️io"
snapshot = standard / "🧬️schema/📸️snapshot/📦️packages/🦀️rust"
name = "semio-s-artifact-stdio-gltf-draco"
workspace_definition = parse_toml((workspace / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
owner = workspace / workspace_definition["dependencies"][name]["path"]
assert owner.relative_to(workspace).as_posix() in workspace_definition["members"]
assert parse_toml((snapshot / "Cargo.toml").read_text(encoding="utf-8"))["dependencies"][name] == {"workspace": True}
assert '#[path = "../../../../🚪️io/🦀️.rs"]' in (snapshot / "🦀️.rs").read_text(encoding="utf-8")
assert "use semio_s_artifact_stdio_gltf_draco as draco;" in (io / "🦀️.rs").read_text(encoding="utf-8")
package = parse_toml((owner / "Cargo.toml").read_text(encoding="utf-8"))
assert package["package"]["name"] == name
assert (owner / package["package"]["workspace"]).resolve() == workspace.resolve()
assert (owner / package["lib"]["path"]).is_file()
assert not package.get("dependencies")

fixtures = owner.parent.parent / "🧪️tests/🧫️fixtures"
cases = {}
for path in sorted(fixtures.glob("*.json")):
    corpus = loads(path.read_text(encoding="utf-8"))
    assert isinstance(corpus, (list, dict)) and corpus
    cases[path.stem] = len(corpus)
assert set(cases) == {"draco", "sizes", "types"}
print(dumps({"crate":name, "fixtures":cases}, sort_keys=True))
