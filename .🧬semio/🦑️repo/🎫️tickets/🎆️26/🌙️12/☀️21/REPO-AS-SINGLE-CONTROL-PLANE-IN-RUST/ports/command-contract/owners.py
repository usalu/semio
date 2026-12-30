"""🗺️ Which crate manifests compile each Rust source: follows `[lib]`/`[[bin]]` roots through `#[path]` and `mod`."""
import os, pathlib, re

root = pathlib.Path.cwd()


def owners():
    """📇️ Source path to the manifests whose module tree reaches it."""
    members = re.findall(r'^\s*"([^"]+)",?$', (root / "Cargo.toml").read_text(encoding="utf8"), re.M)
    result = {}
    for member in members:
        manifest = root / member / "Cargo.toml"
        if not manifest.exists():
            continue
        text = manifest.read_text(encoding="utf8")
        starts = []
        for block in re.split(r"^(?=\[)", text, flags=re.M):
            if block.startswith(("[lib]", "[[bin]]")):
                found = re.search(r'^path = "([^"]+)"', block, re.M)
                starts += [found[1] if found else "src/lib.rs"]
        queue, seen = [pathlib.Path(os.path.normpath(manifest.parent / start)) for start in starts], set()
        while queue:
            source = queue.pop()
            if source in seen or not source.is_file():
                continue
            seen.add(source)
            result.setdefault(source, set()).add(manifest)
            body = source.read_text(encoding="utf8")
            for path in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', body) + re.findall(r'include!\("([^"]+\.rs)"\)', body):
                queue.append(pathlib.Path(os.path.normpath(source.parent / path)))
            for name in re.findall(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;", body, re.M):
                folder = source.parent if source.name in ("🦀️.rs", "lib.rs", "main.rs", "mod.rs") else source.parent / source.stem
                queue += [folder / f"{name}.rs", folder / name / "mod.rs"]
    return result
