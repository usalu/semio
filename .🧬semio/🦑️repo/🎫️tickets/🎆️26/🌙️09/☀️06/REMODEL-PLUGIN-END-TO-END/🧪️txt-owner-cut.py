"""🧾 Produce the Obj and STL TxtSnapshot dependency patch without editing sources."""

import difflib
import os
from pathlib import Path
import tomllib

root = Path.cwd()
stdio = root / "✏️s" / "🔌️plugins" / "🗄️stdio" / "🗿️artifacts"
aggregate = "semio-s-artifact-stdio-txt"
leaf = aggregate + "-schema"
txt = stdio / "🔤️txt"
owner = next(
    p.parent for p in txt.rglob("Cargo.toml")
    if tomllib.loads(p.read_text()).get("package", {}).get("name") == leaf
)
old_import = "use semio_s_artifact_stdio_txt::TxtSnapshot;"
new_import = "use semio_s_artifact_stdio_txt_schema::standards::v_utf_8::subsets::any::schema::snapshot::TxtSnapshot;"
patch = []


def diff(file, old, new):
    if old == new:
        return
    name = file.relative_to(root).as_posix()
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), f"a/{name}", f"b/{name}"))


references = 0
for target in (stdio / "🗽️obj", stdio / "🔺️stl"):
    for file in sorted(target.rglob("Cargo.toml")):
        previous = file.read_text()
        if file.parent == target:
            path = Path(os.path.relpath(owner, target)).as_posix()
            block = f'[workspace.dependencies.{aggregate}]\npath = "../🔤️txt/📦️packages/🦀️rust"'
            assert previous.count(block) == 1
            updated = previous.replace(block, f'[workspace.dependencies.{leaf}]\npath = "{path}"')
            assert (target / tomllib.loads(updated)["workspace"]["dependencies"][leaf]["path"]).resolve() == owner
        else:
            updated = previous.replace(f"{aggregate} = {{ workspace = true }}", f"{leaf} = {{ workspace = true }}")
            tomllib.loads(updated)
        diff(file, previous, updated)
    for file in sorted(target.rglob("*.rs")):
        previous = file.read_text()
        if old_import in previous:
            references += previous.count(old_import)
            diff(file, previous, previous.replace(old_import, new_import))

assert references == 4
print("".join(patch), end="")
