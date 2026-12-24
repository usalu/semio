"""🔎️ Lists public items of the renderer that code names through a crate path or an explicit `pub use` list, but that no root exports. A reading aid, not a compiler: it knows explicit lists and globs only."""
import os, pathlib, re, sys
TREE = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path.home() / ".frz-native/tree")
ENGINE = TREE / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
text = {}
for folder, folders, files in os.walk(ENGINE):
    folders[:] = [f for f in folders if f not in ("node_modules", "target") and not os.path.islink(os.path.join(folder, f))]
    for name in files:
        if name.endswith(".rs"):
            text[pathlib.Path(folder, name)] = pathlib.Path(folder, name).read_text(errors="replace")
ITEM = re.compile(r"^\s*pub (?:async |const |unsafe )*(?:fn|const|static|struct|enum|trait|type) (\w+)", re.M)
MOUNT = re.compile(r'#\[path = "([^"]+)"\]\s*(?:pub(?:\([^)]*\))? )?mod (\w+);')
memo = {}


def exported(file, seen=()):
    """Every name a `use module::*` of this file yields, as far as lists and globs tell."""
    file = pathlib.Path(os.path.normpath(file))
    if file in memo or file in seen or file not in text:
        return memo.get(file, set())
    body = text[file]
    names = set(ITEM.findall(re.sub(r"(?ms)^#\[cfg\(test\)\]\s*mod \w+ \{.*?^\}", "", body)))
    mounts = {name: file.parent / path for path, name in MOUNT.findall(body)}
    names |= set(re.findall(r"^pub mod (\w+)", body, re.M)) | {m for p, m in MOUNT.findall(body) if re.search(rf"pub mod {m};", body)}
    for module, rest in re.findall(r"^pub use (?:self::|crate::)?(\w+)::(.*?);", body, re.M | re.S):
        if rest.strip() == "*" and module in mounts:
            names |= exported(mounts[module], (*seen, file))
        elif rest.strip() != "*":
            names |= set(re.findall(r"(\w+)\s*(?=[,}\s]|$)", rest)) | set(re.findall(r"\bas (\w+)", rest))
        else:
            names.add("*" + module)
    memo[file] = names
    return names


crates = {}
for manifest in ENGINE.rglob("Cargo.toml"):
    if "node_modules" in manifest.parts:
        continue
    body = manifest.read_text()
    name, lib = re.search(r'^name = "([^"]+)"', body, re.M), re.search(r'\[lib\][^\[]*?path = "([^"]+)"', body, re.S)
    if name and lib:
        crates[name.group(1).replace("-", "_")] = manifest.parent / lib.group(1)
missing = {}
for file, body in text.items():
    for crate, name in re.findall(r"\b(semio_renderer_wgpu_\w+)::(\w+)", body):
        if crate in crates:
            names = exported(crates[crate])
            globs = [n[1:] for n in names if n.startswith("*")]
            if name not in names and not any(g in crates and name in exported(crates[g]) for g in globs) and not [g for g in globs if g not in crates]:
                missing.setdefault((crate, name), []).append(str(file.relative_to(ENGINE)))
for (crate, name), files in sorted(missing.items()):
    print(f"{crate}::{name}  <- {files[0][-110:]} ({len(files)})")
print(len(missing), "suspicious names in", len(crates), "crates")
