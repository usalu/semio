"""🔒️ The dependency edges the design B changes add, written into every `Cargo.lock` that holds the depending crate, so a `--locked`
build accepts the tree: `serde_json` of the render crate (window-history-refusal) and the replay initializer of the store sync tests
(window-law). Cargo records the dev-dependencies of workspace members only, and a crate outside the folder of a lock file is no
member of its workspace: there a dev edge is taken out again. Run after those scripts. `--check`, `--root <tree>`; files are
replaced atomically."""
import os, pathlib, re, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
MODULES = root / "🧰️framework/🛍️products/💻️os/🔨️modules"
DECLARED = [("semio-plugin-instance-render", "serde_json", MODULES / "🔌️plugin/🧵️instance/🖼️render/📦️packages/🦀️rust/Cargo.toml"), ("semio-os-store-sync-tests-2", "semio-os-store-initialization-replay", MODULES / "🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/Cargo.toml")]
EDGES = [(crate, dependency) for crate, dependency, manifest in DECLARED if re.search(r"^%s *=" % re.escape(dependency), manifest.read_text(), re.M)]
def development_only(dependency, manifest):
    sections = re.split(r"^(\[[^\]]+\])$", manifest.read_text(), flags=re.M)
    holding = [header for header, body in zip(sections[1::2], sections[2::2]) if re.search(r"^%s *=" % re.escape(dependency), body, re.M)]
    return bool(holding) and all("dev-dependencies" in header for header in holding)

DEVELOPMENT = {(crate, dependency): manifest.parent for crate, dependency, manifest in DECLARED if development_only(dependency, manifest)}
print("declared:", ", ".join(crate + " -> " + dependency for crate, dependency in EDGES) or "none")
changed = 0
for folder, folders, files in os.walk(root):
    folders[:] = [name for name in folders if name not in ("node_modules", ".cache", "target", "🗑️generated")]
    if "Cargo.lock" not in files:
        continue
    lock = pathlib.Path(folder) / "Cargo.lock"
    blocks = lock.read_text().split("\n\n")
    names = {match[1] for block in blocks for match in [re.search(r'^name = "([^"]+)"', block, re.M)] if match}
    dirty = False
    for crate, dependency in EDGES:
        if crate not in names or dependency not in names:
            continue
        for index, block in enumerate(blocks):
            if f'\nname = "{crate}"\n' not in block or "dependencies = [\n" not in block:
                continue
            head, rest = block.split("dependencies = [\n", 1)
            listed, tail = rest.split("]", 1)
            entries = [line.strip().rstrip(",").strip('"') for line in listed.splitlines() if line.strip()]
            listed_already = any(entry == dependency or entry.startswith(dependency + " ") for entry in entries)
            outside = (crate, dependency) in DEVELOPMENT and not DEVELOPMENT[(crate, dependency)].is_relative_to(folder)
            if listed_already != outside:
                continue
            entries = [entry for entry in entries if entry != dependency] if outside else sorted(entries + [dependency])
            blocks[index] = head + "dependencies = [\n" + "".join(f' "{entry}",\n' for entry in entries) + "]" + tail
            dirty = True
            print(lock.relative_to(root), crate, "-" if outside else "+", dependency)
    if dirty:
        changed += 1
        if "--check" not in sys.argv:
            temporary = lock.with_name("Cargo.lock.edges")
            temporary.write_text("\n\n".join(blocks))
            os.replace(temporary, lock)
print(("would change" if "--check" in sys.argv else "changed"), changed, "lockfiles")
