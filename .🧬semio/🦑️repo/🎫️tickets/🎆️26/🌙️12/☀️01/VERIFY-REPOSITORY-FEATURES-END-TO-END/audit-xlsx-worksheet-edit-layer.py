"""🧪 Verify worksheet edit package ownership, dependency direction and registration."""
from pathlib import Path
import tomllib

xlsx = next(Path("✏️s").glob("*/🗄️stdio/🗿️artifacts/📕️xlsx"))
read = lambda path: tomllib.loads(path.read_text())
index = {}
for path in xlsx.rglob("Cargo.toml"):
    data = read(path)
    if "package" in data:
        index[data["package"]["name"]] = (path, data.get("dependencies", {}))

prefix = "semio-s-artifact-stdio-xlsx-base-"
engine = prefix + "worksheet-edit"
model = prefix + "model"
integration = prefix + "sparse-apply"
manifest, dependencies = index[engine]
assert "semio-s-artifact-stdio-xml" in dependencies
assert {dependency for dependency in dependencies if dependency.startswith(prefix)} == {prefix + "vocabulary"}
assert engine in index[model][1]
assert engine in index[integration][1]
for owner in (model, integration):
    owner_manifest, declared = index[owner]
    assert (owner_manifest.parent / declared[engine]["path"] / "Cargo.toml").resolve() == manifest.resolve()

member = manifest.parent.relative_to(xlsx).as_posix()
assert member in read(xlsx / "Cargo.toml")["workspace"]["members"]
locked = {entry["name"]: entry.get("dependencies", []) for entry in read(xlsx / "Cargo.lock")["package"]}
assert set(dependencies) == set(locked[engine])
assert all(engine in locked[owner] for owner in (model, integration))
assert not any(path.name in {"candidate-slot.rs", "indexed-insertion.rs", "sparse-swap.rs"} for path in index[integration][0].parents[2].glob("*.rs"))
engine_root=manifest.parents[2]
assert (engine_root/"authored-insertion.rs").is_file()
model_diff=next(xlsx.rglob("🧱️base/🧬️schema/🔺️diff/🦀️.rs")).read_text()
assert "pub mod worksheet_insertion {" not in model_diff
assert "::authored_insertion as worksheet_insertion" in model_diff
print("The XLSX model and integration use the same worksheet engine without a model dependency cycle.")
