"""🔭️ Looks one crate past the named ones: every direct dependent under the plugins, its mounted files and the crates its
library sources name but its manifest lacks. behind.py <tree> <package>…"""
import os, pathlib, re, subprocess, sys

tree = pathlib.Path(sys.argv[1])
plugins = tree / "✏️s/🔌️plugins"
named = set(sys.argv[2:])
manifests = {}
for folder, folders, files in os.walk(plugins):
    folders[:] = [f for f in folders if f not in ("target", "node_modules")]
    if "Cargo.toml" in files:
        manifest = pathlib.Path(folder) / "Cargo.toml"
        found = re.search(r'^\[package\][^\[]*?^name = "([^"]+)"', manifest.read_text(errors="replace"), re.M | re.S)
        if found:
            manifests[found[1]] = manifest

def missing_mounts(manifest):
    text = manifest.read_text()
    library = re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"', text, re.S)
    queue = [manifest.parent / (library[1] if library else "src/lib.rs")]
    seen, missing = set(), []
    while queue:
        path = pathlib.Path(os.path.normpath(queue.pop()))
        if path in seen:
            continue
        seen.add(path)
        if not path.exists():
            missing.append(path.relative_to(tree).as_posix())
            continue
        source = re.sub(r"//[^\n]*", "", path.read_text(errors="replace"))
        source = re.sub(r"#\[cfg\(test\)\]\s*(#\[path\s*=\s*\"[^\"]*\"\]\s*)?(pub )?mod \w+\s*;", "", source)
        for mount in re.finditer(r'#\[path\s*=\s*"([^"]+\.rs)"\]|include!\("([^"]+\.rs)"\)', source):
            queue.append(path.parent / (mount[1] or mount[2]))
    return missing, len(seen)

wanted = [n for n, m in manifests.items() if n in named or any(re.search(rf"^{re.escape(d)}\s*=|^\[dependencies\.{re.escape(d)}\]", m.read_text().split("[dev-dependencies]")[0], re.M) for d in named)]
for name in sorted(wanted):
    missing, count = missing_mounts(manifests[name])
    print(("named " if name in named else "behind"), name, count, "files", "MISSING " + " ".join(missing[:3]) if missing else "")
print("MANIFESTS", " ".join(str(manifests[n]).replace(" ", "\\ ") for n in sorted(wanted)))
