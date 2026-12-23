"""🧵️ Rebases the numbered patches of this folder onto the current live files.

Keeps one snapshot of the live files the patches were made for (`base/`) in a work folder. When a live file changed since,
its edit is merged three ways into every stage and the patches are written anew. A conflict changes no patch: the marked file
lies in `<work folder>/conflicts/<stage>/`; put the resolved file under `<work folder>/resolved/<stage>/` and run again.

Usage: python3 -I rebase-patches.py <work folder> [--write]   (without --write it only checks)
"""
import glob, os, re, shutil, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE[: HERE.index("/.🧬semio/")]
WORK, WRITE = os.path.abspath(sys.argv[1]), "--write" in sys.argv
PATCHES = sorted(glob.glob(HERE + "/[0-9][0-9]-*.patch"))


def read(path):
    with open(path, "rb") as file:
        return file.read()


def write(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as file:
        file.write(data)


def tree(folder):
    return {os.path.relpath(os.path.join(d, f), folder) for d, _, names in os.walk(folder) for f in names}


def touched(patch):
    return {name for name in re.findall(r"^(?:--- a|\+\+\+ b)/([^\t\n\r]+)", read(patch).decode(), re.M)}


def stages(base, target):
    """🪜️ Applies the patches one by one on a copy of `base`; returns the stage folders or the first failure."""
    shutil.rmtree(target, ignore_errors=True)
    shutil.copytree(base, target + "/0")
    for at, patch in enumerate(PATCHES, 1):
        shutil.copytree(f"{target}/{at - 1}", f"{target}/{at}")
        run = subprocess.run(["patch", "-p1", "-E", "-F0", "--no-backup-if-mismatch", "-i", patch], cwd=f"{target}/{at}", capture_output=True, text=True)
        if run.returncode:
            return None, os.path.basename(patch) + "\n" + run.stdout[-1500:]
    return [f"{target}/{at}" for at in range(len(PATCHES) + 1)], ""


def render(before, after):
    text = []
    for name in sorted(tree(before) | tree(after)):
        old, new = os.path.join(before, name), os.path.join(after, name)
        have = os.path.exists(old), os.path.exists(new)
        if all(have) and read(old) == read(new):
            continue
        labels = [("a/" if at == 0 else "b/") + name if have[at] else "/dev/null" for at in (0, 1)]
        text.append(subprocess.run(["diff", "-u", "-L", labels[0], "-L", labels[1], old if have[0] else "/dev/null", new if have[1] else "/dev/null"], capture_output=True).stdout)
    return b"".join(text)


def main():
    names = set().union(*map(touched, PATCHES))
    live = WORK + "/live"
    shutil.rmtree(live, ignore_errors=True)
    for name in names:
        if os.path.exists(f"{ROOT}/{name}"):
            write(f"{live}/{name}", read(f"{ROOT}/{name}"))
    clean, failure = stages(live, WORK + "/check")
    if clean:
        print("all", len(PATCHES), "patches apply to the live files")
        shutil.rmtree(WORK + "/base", ignore_errors=True)
        shutil.copytree(live, WORK + "/base")
        return 0
    print("needs a rebase:", failure.splitlines()[0])
    shutil.rmtree(WORK + "/conflicts", ignore_errors=True)
    old, failure = stages(WORK + "/base", WORK + "/old")
    if not old:
        sys.exit("the snapshot does not match the patches: " + failure)
    drift = sorted(n for n in tree(live) | tree(old[0]) if not (os.path.exists(f"{live}/{n}") and os.path.exists(f"{old[0]}/{n}") and read(f"{live}/{n}") == read(f"{old[0]}/{n}")))
    conflicts = []
    for name in drift:
        print("changed live:", name)
        if not (os.path.exists(f"{live}/{name}") and os.path.exists(f"{old[0]}/{name}")):
            conflicts.append((name, "file appeared or vanished in the live tree"))
            continue
        before, after = read(f"{old[0]}/{name}"), read(f"{live}/{name}")
        write(f"{old[0]}/{name}", after)
        for at, stage in enumerate(old[1:], 1):
            path, resolved = f"{stage}/{name}", f"{WORK}/resolved/{at}/{name}"
            if not os.path.exists(path):
                conflicts.append((name, f"deleted by {os.path.basename(PATCHES[at - 1])}, but edited live"))
                break
            mine = read(path)
            if mine == before:
                merged = after
            elif os.path.exists(resolved):
                merged = read(resolved)
            else:
                write(f"{WORK}/merge/base", before)
                write(f"{WORK}/merge/live", after)
                run = subprocess.run(["git", "merge-file", "-p", "-L", "patch", "-L", "base", "-L", "live", path, f"{WORK}/merge/base", f"{WORK}/merge/live"], capture_output=True, cwd=WORK)
                merged = run.stdout
                if run.returncode:
                    write(f"{WORK}/conflicts/{at}/{name}", merged)
                    conflicts.append((name, f"{os.path.basename(PATCHES[at - 1])} (stage {at})"))
                    break
            write(path, merged)
            before, after = mine, merged
    if conflicts:
        print("CONFLICTS, no patch changed:", *(f"\n  {where}: {name}" for name, where in conflicts))
        return 1
    fresh = [render(old[at], old[at + 1]) for at in range(len(PATCHES))]
    if WRITE:
        for patch, data in zip(PATCHES, fresh):
            write(patch, data)
        shutil.rmtree(WORK + "/resolved", ignore_errors=True)
        shutil.rmtree(WORK + "/base")
        shutil.copytree(live, WORK + "/base")
        again, failure = stages(live, WORK + "/check")
        print("rebased; apply check:", "clean" if again else failure)
        return 0 if again else 1
    print("can be merged; run again with --write")
    return 0


sys.exit(main())
