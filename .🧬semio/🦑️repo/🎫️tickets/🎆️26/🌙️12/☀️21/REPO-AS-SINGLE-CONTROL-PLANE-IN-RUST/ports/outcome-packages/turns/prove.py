"""🧾️ Applies the waiting turns one after another on copies of only the files they touch, never on the live tree: python3 -I prove.py <empty folder> <patch>…
The patches come in their order; each must apply without fuzz, and no file may end up empty."""
import os, pathlib, re, shutil, subprocess, sys

live, folder = pathlib.Path("/Users/ueli/Documents/semio"), pathlib.Path(sys.argv[1]).resolve()
patches = [pathlib.Path(word).resolve() for word in sys.argv[2:]]
if folder.exists() and any(folder.iterdir()):
    sys.exit("the folder is not empty")
for patch in patches:
    text = patch.read_bytes().decode("utf8", "replace")
    for name in {*re.findall(r"^(?:---|\+\+\+) [ab]/(.*?)(?:\t.*)?$", text, re.M), *re.findall(r"^diff --git a/(.*) b/\1$", text, re.M)}:
        if (live / name).is_file() and not (folder / name).exists():
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(live / name, folder / name)
empty = {path for path in folder.rglob("*") if path.is_file() and not path.stat().st_size}
for patch in patches:
    done = subprocess.run(["git", "apply", str(patch)], cwd=folder, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(folder.parent)})
    print("fits" if done.returncode == 0 else "REFUSED", patch.name, done.stderr[-500:])
    if done.returncode:
        sys.exit(1)
fresh = [str(path.relative_to(folder)) for path in folder.rglob("*") if path.is_file() and not path.stat().st_size and path not in empty]
sys.exit("emptied: " + ", ".join(fresh) if fresh else 0)
