from pathlib import Path
import re, tomllib

xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
base = xlsx / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
nav = "semio-s-artifact-stdio-xlsx-navigation"
rules = "semio-s-artifact-stdio-xlsx-edit-rules"
revision = "semio-s-artifact-stdio-xlsx-base-worksheet-revision"
base_name = "semio-s-artifact-stdio-xlsx-base"
vocabulary = "semio-s-artifact-stdio-xlsx-base-vocabulary"
packages = {
    nav: base / "✏️editor/🔎️find/📦️packages/🦀️rust/Cargo.toml",
    rules: base / "✏️editor/🧭️edit-rules/📦️packages/🦀️rust/Cargo.toml",
}
package_deps = {}
for name, path in packages.items():
    data = tomllib.loads(path.read_text())
    package_deps[name] = sorted(set(data["dependencies"]) | set(data.get("dev-dependencies", {})))
package_deps[revision] = ["semio-s-artifact-stdio-xml"]

def update(path):
    text = path.read_text()
    blocks = text.split("[[package]]")
    def name(block):
        match = re.search(r'^name = "([^"]+)"$', block, re.M)
        return match.group(1) if match else None
    names = [name(block) for block in blocks[1:]]
    if len(set(names)) != len(names):
        raise RuntimeError("unsafe name-only lock rewrite: duplicate versions exist")
    existing = {name(block): block for block in blocks[1:]}
    additions = {}
    if base_name in existing:
        additions[base_name] = [nav, rules]
    if vocabulary in existing:
        additions[vocabulary] = [revision]
    if not additions: return
    for target, added in additions.items():
        block = existing[target]
        marker = "dependencies = [\n"
        assert marker in block, (path, target)
        for dep in added:
            if f' "{dep}",\n' not in block:
                block = block.replace(marker, marker + f' "{dep}",\n', 1)
        lines = block.splitlines(keepends=True)
        a = next(i for i, line in enumerate(lines) if line == marker)
        b = next(i for i in range(a + 1, len(lines)) if lines[i] == "]\n")
        lines[a+1:b] = sorted(lines[a+1:b])
        existing[target] = "".join(lines)
    needed = set(sum(additions.values(), []))
    for target in needed:
        if target not in existing:
            dep_lines = "".join(f' "{dep}",\n' for dep in package_deps[target])
            existing[target] = f'\nname = "{target}"\nversion = "0.1.0"\ndependencies = [\n{dep_lines}]\n\n'
    original_order = [name(block) for block in blocks[1:]]
    for target in sorted(needed - set(original_order)):
        position = next((i for i, value in enumerate(original_order) if value > target), len(original_order))
        original_order.insert(position, target)
    path.write_text(blocks[0] + "".join("[[package]]" + existing[name] for name in original_order))

for path in [xlsx / "Cargo.lock", Path("🌎️hub/Cargo.lock"), Path("✏️s/Cargo.lock")]:
    if path.exists(): update(path)
