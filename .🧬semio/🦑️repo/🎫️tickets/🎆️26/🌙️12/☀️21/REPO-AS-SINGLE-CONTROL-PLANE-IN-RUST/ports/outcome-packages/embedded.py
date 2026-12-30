"""📎️ Names every file a Rust source embeds or mounts that exists before a set of patches and not after them, or that a changed source names and nobody brings: python3 -I embedded.py <tree> <patch>…
Reads `include_str!`, `include_bytes!`, `include!` with a plain literal and `#[path = "…"]`. A name that is absent before and after in an unchanged source is not reported: nested modules resolve their paths differently."""
import os, pathlib, re, shutil, subprocess, sys, tempfile

RULE = re.compile(r'include(?:_str|_bytes)?!\s*\(\s*"([^"\\]*)"\s*,?\s*\)|^\s*#\[path\s*=\s*"([^"\\]+)"\]', re.M)
SKIP = {"node_modules", "target", ".cache", ".git", ".venv", "🗑️generated", ".🧬semio"}

def names(source, text):
    """The paths a source names, seen from the root of the tree."""
    text = "\n".join("" if line.lstrip().startswith("//") else line for line in text.split("\n"))
    return {os.path.normpath(os.path.join(os.path.dirname(source), match[1] or match[2])) for match in RULE.finditer(text)}

def sources(tree):
    for folder, folders, files in os.walk(tree):
        folders[:] = [name for name in folders if name not in SKIP]
        for name in files:
            if name.endswith(".rs"):
                yield os.path.relpath(os.path.join(folder, name), tree)

def broken(tree, stage, touched):
    """Pairs (source, named file) that the staged result of the `touched` files leaves without a file."""
    now = lambda name: (stage / name).exists() if name in touched else (tree / name).exists() or (stage / name).is_dir()
    rows = []
    for source in sorted({*sources(tree), *(name for name in touched if name.endswith(".rs"))}):
        after = (stage if source in touched else tree) / source
        if not after.is_file():
            continue
        wanted = names(source, after.read_text(encoding="utf8", errors="replace"))
        lost = {name for name in wanted if not now(name)}
        if lost and (tree / source).is_file():
            known = names(source, (tree / source).read_text(encoding="utf8", errors="replace"))
            lost -= {name for name in lost if name in known and not (tree / name).exists()}
        rows += [(source, name) for name in sorted(lost)]
    return rows

if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    tree, patches = pathlib.Path(sys.argv[1]).resolve(), [pathlib.Path(word).resolve() for word in sys.argv[2:]]
    with tempfile.TemporaryDirectory() as place:
        stage, touched = pathlib.Path(place), set()
        for patch in patches:
            text = patch.read_bytes().decode("utf8", "replace")
            for name in {*re.findall(r"^diff --git a/(.*) b/\1$", text, re.M), *re.findall(r"^(?:--- a|\+\+\+ b)/(.*?)(?:\t.*)?$", text, re.M)} - touched:
                touched.add(name)
                if (tree / name).is_file():
                    (stage / name).parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(tree / name, stage / name)
        bad = 0
        for patch in patches:
            done = subprocess.run(["git", "apply", str(patch)], cwd=stage, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(stage.parent)})
            if done.returncode:
                sys.exit(f"REFUSED {patch.name} {done.stderr[-500:]}")
        rows = broken(tree, stage, touched)
        for source, name in rows:
            print(f"{source}: {name}")
        print(f"{len(patches)} patches fit, {len(touched)} files, broken embedded files: {len(rows)}")
        sys.exit(1 if rows else 0)
