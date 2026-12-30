"""📦️ Gives the page stage ~/.lp/stage its node_modules: APFS clones of the installed packages of the live tree (the live bun.lock equals the stage one), workspace links pointing into the stage, nested package folders cloned where the stage holds their package. Keeps what is already there, writes nothing into the live tree and touches no Rust or Cargo file. Usage: stage-modules.py"""
import os, pathlib, re, subprocess, sys

LIVE = pathlib.Path(__file__).resolve().parents[7]
STAGE = pathlib.Path(os.environ.get("STAGE_ROOT", os.path.expanduser("~/.lp/stage")))
SOURCES = ("✏️s", "🧰️framework", "🌎️hub")
SKIPPED = {"node_modules", "target", ".git", ".cache", "dist"}


INSTALLS = {}


def redirected(link):
    goal = os.readlink(link)
    for base, mirror in INSTALLS.items():
        if goal.startswith(f"{base}{os.sep}") and (mirror / goal[len(base) + 1:]).exists():
            return str(mirror / goal[len(base) + 1:])
    installed = re.match(r".*/\.cache/b/d/m/j/[0-9a-f]+/node_modules/(.+)$", goal)
    if installed and (STAGE / "node_modules" / installed[1]).exists():
        return str(STAGE / "node_modules" / installed[1])
    if not os.path.isabs(goal) or not goal.startswith(f"{LIVE}{os.sep}"):
        return None
    inside = goal[len(str(LIVE)) + 1:]
    return str(STAGE / inside) if inside.split(os.sep)[0] in SOURCES else None


def clone(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cp", "-cRP", str(source), str(target)], check=True)


def merge(source, target):
    target.mkdir(parents=True, exist_ok=True)
    made = 0
    for entry in sorted(os.scandir(source), key=lambda item: item.name):
        goal = target / entry.name
        if entry.is_dir(follow_symlinks=False) and entry.name.startswith("@"):
            made += merge(pathlib.Path(entry.path), goal)
            continue
        if goal.is_symlink() or goal.exists():
            continue
        inside = entry.is_symlink() and redirected(entry.path)
        if inside:
            os.symlink(inside, goal)
        else:
            clone(pathlib.Path(entry.path), goal)
        made += 1
    return made


def relink(modules):
    count = 0
    for scope in [modules, *[pathlib.Path(entry.path) for entry in os.scandir(modules) if entry.name.startswith("@") and entry.is_dir(follow_symlinks=False)]]:
        os.chmod(scope, os.stat(scope).st_mode | 0o200)
        for entry in os.scandir(scope):
            inside = entry.is_symlink() and redirected(entry.path)
            if inside:
                os.remove(entry.path)
                os.symlink(inside, entry.path)
                count += 1
    return count


def folders():
    for name in SOURCES:
        for folder, names, _ in os.walk(LIVE / name):
            if "node_modules" in names:
                yield pathlib.Path(folder) / "node_modules"
            names[:] = [item for item in names if item not in SKIPPED]


if __name__ == "__main__":
    root = (LIVE / "node_modules").resolve()
    INSTALLS[str(root)] = STAGE / "node_modules"
    for source in folders():
        if source.exists():
            INSTALLS.setdefault(str(source.resolve()), STAGE / source.relative_to(LIVE))
    print("root:", merge(root, STAGE / "node_modules"), "entries added", flush=True)
    nested = links = 0
    for source in folders():
        target = STAGE / source.relative_to(LIVE)
        if target.parent.is_dir() and source.exists():
            if not target.exists():
                merge(source.resolve(), target)
                nested += 1
            links += relink(target)
    print("nested:", nested, "folders added,", links, "workspace links redirected into the stage")
