"""🧩️ Builds the 1223d overlay outside the repository from the frozen tree (~/.frz/bim) as it is now, against one base snapshot.
The BIM plugin folder is compared as a whole. Framework files come from the patch list (1223d-patches.txt) alone: the two framework states
differ for other reasons. Where the base has another version of such a file, the patches' change is merged onto it (diff3, the frozen tree's
own base recovered by reversing the patches). Cargo.lock files are left to the snapshot, which republishes them. Writes <out>/tree and
<out>/list.txt; stops with a list when a patch is half there or its change does not fit the base.
usage: python3 -I make-1223d.py <base-snapshot-root> <out-dir>"""
import os, re, shutil, subprocess, sys

ticket = os.path.dirname(os.path.abspath(__file__))
base, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
frozen = os.path.expanduser("~/.frz/bim")
plugin = "✏️s/🔌️plugins/🏙️bim"
tree, origin = out + "/tree", out + "/frozen-base"
shutil.rmtree(out, ignore_errors=True)
os.makedirs(origin)

def text(path):
    return open(path, encoding="utf8").read()

def same(left, right):
    return os.path.isfile(left) and os.path.isfile(right) and open(left, "rb").read() == open(right, "rb").read()

def place(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copyfile(source, target)

def patch(name, *flags):
    return subprocess.run(["patch", "-p1", "-F0", "-f", "--no-backup-if-mismatch", "-d", origin, "-i", ticket + "/" + name, *flags],
                          capture_output=True, text=True, errors="replace")

held = {row.split("\t")[1] for row in open(base + "/.snapshot.rows", encoding="utf8") if row.startswith("f\t")}
patches = [line.strip() for line in text(ticket + "/1223d-patches.txt").splitlines() if line.strip() and not line.startswith("#")]
targets = sorted({path.rstrip() for name in patches for path in re.findall(r"(?m)^(?:\+\+\+|---) [ab]/([^\t\n]+)", text(ticket + "/" + name))
                  if not path.rstrip().endswith("Cargo.lock") and not path.startswith(plugin + "/")})
for path in targets:
    if os.path.isfile(frozen + "/" + path):
        place(frozen + "/" + path, origin + "/" + path)
absent, broken = [], []
for name in reversed(patches):
    # Hunks of the BIM plugin and of locks have no file here; `patch -f` skips them, so only failed hunks count.
    if "FAILED" not in patch(name, "-R", "--dry-run").stdout:
        patch(name, "-R")
    elif "FAILED" not in patch(name, "--dry-run").stdout:
        absent.append(name)
    else:
        broken.append(name)
for name in reversed(absent):
    print("[1223d] not in ~/.frz/bim, left out:", name)
if broken:
    sys.exit("[1223d] patches that are neither in ~/.frz/bim nor apply to it (changed after they were applied?):\n" + "\n".join(broken))

def files(root, folder):
    for parent, folders, names in os.walk(root + "/" + folder):
        folders[:] = [name for name in folders if name not in ("node_modules", "target", ".cache", ".🧬semio")]
        for name in names:
            if name != ".DS_Store" and not name.endswith((".rej", ".orig")) and not os.path.islink(parent + "/" + name):
                yield os.path.relpath(parent + "/" + name, root)

listed, merged, conflicts = [], [], []
bim = set(files(frozen, plugin))
for path in sorted(bim | {path for path in held if path.startswith(plugin + "/")}):
    if path not in bim:
        listed.append(path)
    elif not same(frozen + "/" + path, base + "/" + path):
        place(frozen + "/" + path, tree + "/" + path)
        listed.append(path)
plugin_files = len(listed)
for path in targets:
    ours, theirs, common, target = base + "/" + path, frozen + "/" + path, origin + "/" + path, tree + "/" + path
    if same(common, theirs) or same(ours, theirs):
        continue
    if not os.path.isfile(theirs):
        if path in held:
            listed.append(path)
        continue
    if not os.path.isfile(ours) or same(ours, common):
        place(theirs, target)
    elif not os.path.isfile(common):
        conflicts.append(path + "  (added by a patch, but the base already has another file there)")
        continue
    else:
        result = subprocess.run(["diff3", "-m", ours, common, theirs], capture_output=True)
        if result.returncode:
            conflicts.append(path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        open(target, "wb").write(result.stdout)
        merged.append(path)
    listed.append(path)
open(out + "/list.txt", "w", encoding="utf8").write("".join(path + "\n" for path in listed))
print("[1223d] %d files: %d BIM, %d framework (%d merged onto the base)" % (len(listed), plugin_files, len(listed) - plugin_files, len(merged)))
if conflicts:
    sys.exit("[1223d] changes that do not fit the base, overlay not usable:\n" + "\n".join(conflicts))
