"""🧭️ Prints the one workspace manifest that holds all named crates, or explains on stderr which crate lives where."""
import glob, os, re, sys

WORKSPACES = ["✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml", "🧰️framework/Cargo.toml", "Cargo.toml"]


def names(manifest):
    text = open(manifest, encoding="utf-8").read()
    listed = re.search(r"(?ms)^\s*members\s*=\s*\[(.*?)^\s*\]", text) or re.search(r"(?s)members\s*=\s*\[(.*?)\]", text)
    found = set()
    for member in re.findall(r'"([^"]+)"', listed.group(1)) if listed else []:
        for folder in glob.glob(os.path.join(os.path.dirname(manifest), member)) if "*" in member else [os.path.join(os.path.dirname(manifest), member)]:
            try:
                package = re.search(r'(?ms)^\[package\].*?^name\s*=\s*"([^"]+)"', open(os.path.join(folder, "Cargo.toml"), encoding="utf-8").read())
            except OSError:
                continue
            if package:
                found.add(package.group(1))
    return found


held = {manifest: names(manifest) for manifest in WORKSPACES}
for manifest in WORKSPACES:
    if set(sys.argv[1:]) <= held[manifest]:
        print(manifest)
        sys.exit(0)
for crate in sys.argv[1:]:
    print(crate, "->", [manifest for manifest in WORKSPACES if crate in held[manifest]] or "not found", file=sys.stderr)
print("No single workspace holds all of them: run one command per workspace.", file=sys.stderr)
sys.exit(2)
