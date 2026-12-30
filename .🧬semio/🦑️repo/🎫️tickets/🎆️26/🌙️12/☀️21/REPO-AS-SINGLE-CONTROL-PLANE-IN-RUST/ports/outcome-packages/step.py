"""🚦️ Puts P9 to P15 and the law in, in their fixed order. Stands after turn 20 and repair-20.

python3 -I step.py check [<tree>]            applies all patches to a copy of only the files they touch
python3 -I step.py apply --apply [<tree>]    does the same, then writes the result into the tree; nothing is written when a patch is refused
python3 -I step.py gate-check | gate-apply --apply [<tree>]    the same for P14-gate alone, after the Windows program is rebuilt"""
import os, pathlib, re, shutil, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import embedded

ORDER = ["P9", "P10", "P11", "P12", "P13", "P14", "P14b", "P15", "law"]
verb, words = (sys.argv[1] if len(sys.argv) > 1 else ""), [word for word in sys.argv[2:] if word != "--apply"]
if verb not in ("check", "apply", "gate-check", "gate-apply"):
    sys.exit(__doc__)
writing = verb.endswith("apply")
if writing and "--apply" not in sys.argv:
    sys.exit("add --apply to write")
tree = pathlib.Path(words[0]).resolve() if words else HERE.parents[8]
if not (tree / "Cargo.toml").is_file():
    sys.exit(f"no tree: {tree}")
patches = [HERE / f"{name}.patch" for name in (["P14-gate"] if verb.startswith("gate") else ORDER)]
touched = sorted({name for patch in patches for name in re.findall(r"^diff --git a/(.*) b/\1$", patch.read_bytes().decode("utf8"), re.M)})
with tempfile.TemporaryDirectory() as place:
    stage = pathlib.Path(place)
    before = {}
    for name in touched:
        if (tree / name).is_file():
            before[name] = (tree / name).read_bytes()
            (stage / name).parent.mkdir(parents=True, exist_ok=True)
            (stage / name).write_bytes(before[name])
    for patch in patches:
        done = subprocess.run(["git", "apply", str(patch)], cwd=stage, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(stage.parent)})
        print("fits" if done.returncode == 0 else "REFUSED", patch.name, done.stderr[-800:])
        if done.returncode:
            sys.exit(1)
    after = {name: (stage / name).read_bytes() for name in touched if (stage / name).is_file()}
    empty = [name for name, data in after.items() if not data and before.get(name)]
    if empty:
        sys.exit("emptied: " + ", ".join(empty))
    lost = embedded.broken(tree, stage, set(touched))
    if lost:
        sys.exit("embedded files are missing: " + ", ".join(f"{source}: {name}" for source, name in lost))
    if writing:
        if any(((tree / name).read_bytes() if (tree / name).is_file() else None) != before.get(name) for name in touched):
            sys.exit("a file changed meanwhile; nothing written")
        for name in touched:
            target = tree / name
            if name in after:
                target.parent.mkdir(parents=True, exist_ok=True)
                if after[name] != before.get(name):
                    fresh = target.with_name(target.name + ".step")
                    fresh.write_bytes(after[name])
                    if name in before:
                        shutil.copymode(target, fresh)
                    os.replace(fresh, target)
            elif target.exists():
                target.unlink()
    print(len(touched), "files", "written" if writing else "checked", "·", len(after.keys() - before.keys()), "new,", len(before.keys() - after.keys()), "deleted")
