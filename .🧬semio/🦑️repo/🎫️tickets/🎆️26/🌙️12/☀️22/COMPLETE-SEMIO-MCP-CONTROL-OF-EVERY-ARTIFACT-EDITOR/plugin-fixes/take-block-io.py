"""📥️ Takes g1-m21's block export and import crates (roots whole, manifests as a union of dependency lines) into a tree: take-block-io.py <fetched> <tree> [--check]."""
import pathlib, re, sys

fetched, tree, check = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), "--check" in sys.argv
ARTIFACTS = "✏️s/🔌️plugins/🧱️block/🗿️artifacts"
IO = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io"

def write(path, text):
    old = path.read_text()
    if old != text:
        print(("would write " if check else "wrote ") + path.relative_to(tree).as_posix())
        if not check:
            path.write_text(text)

for kind in ["◻️2d", "🧊️3d", "🖐️5d"]:
    for direction in ["📤️export", "📥️import"]:
        crate = f"{ARTIFACTS}/{kind}/{IO}/{direction}"
        if (fetched / crate / "🦀️.rs").exists():
            write(tree / crate / "🦀️.rs", (fetched / crate / "🦀️.rs").read_text())
        manifest = f"{crate}/📦️packages/🦀️rust/Cargo.toml"
        if not (fetched / manifest).exists():
            continue
        ours = (tree / manifest).read_text()
        head, rest = ours.split("[dependencies]\n", 1)
        block, separator, tail = rest.partition("\n[")
        lines = block.rstrip("\n").split("\n")
        keys = {line.split("=")[0].strip() for line in lines}
        theirs = (fetched / manifest).read_text().split("[dependencies]\n", 1)[1].partition("\n[")[0]
        lines += [line for line in theirs.split("\n") if "=" in line and line.split("=")[0].strip() not in keys]
        write(tree / manifest, head + "[dependencies]\n" + "\n".join(lines) + "\n" + ("\n[" + tail if separator else ""))
