import re
import subprocess
import sys
import tomllib
from pathlib import Path

owner, report = map(Path, sys.argv[1:3])
apply = sys.argv[3] == "--apply"
manifest = owner.read_text()
doc = tomllib.loads(manifest)
package = doc["package"]["name"]
contract = "semio-framework-dsl-record"
anchor = f'name = "{package}"'
row = f'{contract} = {{ workspace = true }}\n'
workspace = (owner.parent / doc["package"]["workspace"]).resolve()
entry = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["dependencies"][contract]
provider = (workspace / entry["path"] / "Cargo.toml").resolve()
assert tomllib.loads(provider.read_text())["package"]["name"] == contract
emitter = Path("🧰️framework/🔨️modules/🗣️dsl/🧬️schema/✨️derive/🚦️emitters/🦀️.rs").read_text()
assert "::semio_framework_dsl_record::RecordSpec" in emitter and "impl ::semio_framework_dsl_record::DslField" in emitter
if contract in doc["dependencies"]:
    assert doc["dependencies"][contract] == {"workspace": True}
    manifest_after = manifest
else:
    context = 'semio-framework-action-bus = '
    assert manifest.count(context) == 1
    manifest_after = manifest[:manifest.index(context)] + row + manifest[manifest.index(context):]
    doc["dependencies"][contract] = {"workspace": True}
assert tomllib.loads(manifest_after) == doc
found = subprocess.run(["rg", "-l", "-F", "--glob", "Cargo.lock", "--glob", "!.git/**", "--glob", "!.cache/**", "--glob", "!**/node_modules/**", anchor, "."], check=True, capture_output=True, text=True)
locks = sorted({Path(line) for line in found.stdout.splitlines() if not Path(line).parts[0].startswith(".")})
assert {Path("🌎️hub/Cargo.lock"), workspace.relative_to(Path.cwd()) / "Cargo.lock",
        workspace.relative_to(Path.cwd()) / "🗿️artifacts/🧱️din4108/Cargo.lock"}.issubset(locks)
changes = []
for lock in locks:
    before = lock.read_text()
    lock_doc = tomllib.loads(before)
    assert sum(entry["name"] == contract for entry in lock_doc["package"]) == 1, lock
    records = [entry for entry in lock_doc["package"] if entry["name"] == package]
    assert len(records) == 1, lock
    dependencies = records[0]["dependencies"]
    assert dependencies == sorted(dependencies), lock
    if contract in dependencies:
        continue
    fragments = re.split(r"(?=^\[\[package\]\]\s*$)", before, flags=re.M)
    indexes = [i for i, fragment in enumerate(fragments) if anchor in fragment]
    assert len(indexes) == 1, lock
    index = indexes[0]
    neighbor = next(name for name in dependencies if name > contract)
    next_row = f' "{neighbor}",\n'
    assert fragments[index].count(next_row) == 1
    fragments[index] = fragments[index].replace(next_row, f' "{contract}",\n' + next_row)
    dependencies.append(contract)
    dependencies.sort()
    after = "".join(fragments)
    assert tomllib.loads(after) == lock_doc, lock
    changes.append((lock, before, after))
pending = [(owner, manifest, manifest_after)] if manifest_after != manifest else []
pending.extend(changes)
if apply:
    for path, before, after in pending:
        assert len(str(path.resolve())) <= 256, path
        assert path.read_text() == before, f"concurrent edit at {path}"
        path.write_text(after)
        assert path.read_text() == after
    assert pending or report.is_file()
    if pending:
        report.write_text("# Evaluation DSL Record Dependency\n\n"
                          "The evaluation payload selects the existing macro through the linked OS DSL facade. Its expansion explicitly uses the existing internal DSL record crate. The Norm live editor inherits that crate from the Norm workspace. Each affected Cargo.lock inherits one extra dependency under the live-editor package row. Independent TOML checks confirmed that every other package and dependency remained the same.\n\n"
                          + "\n".join(f"- {path}" for path, _, _ in pending) + "\n")
print(f"{len(locks)} relevant lockfiles, {len(changes)} newly required lock edges, {int(manifest_after != manifest)} manifest edge")
if not apply:
    assert not pending, "macro expansion dependency is missing"
