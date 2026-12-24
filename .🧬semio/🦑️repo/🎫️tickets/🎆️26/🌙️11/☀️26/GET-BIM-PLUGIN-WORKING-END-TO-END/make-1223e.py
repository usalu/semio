"""🧩️ Builds the 1223e overlay outside the repository: what ~/.frz/bim-1223e changed against ~/.frz/bim, merged onto one base snapshot.
The BIM plugin is taken from ~/.frz/bim-1223e as a whole; files of it that the base has in a third version are named. Elsewhere the base (1223d)
and ~/.frz/bim differ for other reasons, so every changed file is merged three ways: base snapshot, ~/.frz/bim as the common state,
~/.frz/bim-1223e. Cargo.lock files outside the BIM plugin are left to the snapshot, which republishes them. Writes <out>/tree and
<out>/list.txt (a listed path missing in the tree is removed); stops with a list when a change does not fit the base. The patches in the tree are listed in 1223e-patches.txt.
usage: python3 -I make-1223e.py <base-snapshot-root> <out-dir>"""
import filecmp, os, re, shutil, subprocess, sys, tempfile

base, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
common, wanted = os.path.expanduser("~/.frz/bim"), os.path.expanduser("~/.frz/bim-1223e")
plugin = "✏️s/🔌️plugins/🏙️bim/"
tree = out + "/tree"
SKIP = {"node_modules", "target", ".cache", ".git", ".🧬semio", "__pycache__", "🗑️generated"}

def files(root):
    for parent, folders, names in os.walk(root):
        folders[:] = [name for name in folders if name not in SKIP and not os.path.islink(parent + "/" + name)]
        for name in names:
            if name != ".DS_Store" and not name.endswith((".rej", ".orig")) and not os.path.islink(parent + "/" + name):
                yield os.path.relpath(parent + "/" + name, root)

def same(left, right):
    return os.path.isfile(left) and os.path.isfile(right) and filecmp.cmp(left, right, False)

def place(path, data):
    os.makedirs(os.path.dirname(tree + "/" + path), exist_ok=True)
    open(tree + "/" + path, "wb").write(data)

def merge(ours, old, new):
    """🔀️ Merges line by line with the line ends of the base; when that conflicts, once more with the names of `export { … }` and `import { … }` lines on lines of their own."""
    texts = [open(path, "rb").read() for path in (ours, old, new)]
    crlf = b"\r\n" in texts[0]
    texts = [text.replace(b"\r\n", b"\n") for text in texts]
    split = lambda text: re.sub(rb"(?m)^(?:export|import) \{.*$", lambda line: line[0].replace(b", ", b",\x1f\n"), text)
    with tempfile.TemporaryDirectory() as room:
        for shape in (lambda text: text, split):
            for name, text in zip("abc", texts):
                open(room + "/" + name, "wb").write(shape(text))
            result = subprocess.run(["diff3", "-m", room + "/a", room + "/b", room + "/c"], capture_output=True)
            if result.returncode == 0:
                break
    if any(b"\0" in text for text in texts):
        sys.exit("[1223e] %s is not text and cannot be merged" % ours)
    data = result.stdout.replace(b",\x1f\n", b", ")
    return data.replace(b"\n", b"\r\n") if crlf else data, result.returncode

def added(old, new):
    """➕️ The words one side added, each of which a merge must keep."""
    words = [set(re.findall(rb"\w{4,}", open(path, "rb").read())) for path in (old, new)]
    return sorted(words[1] - words[0])

held = {row.split("\t")[1] for row in open(base + "/.snapshot.rows", encoding="utf8") if row.startswith("f\t")}
before, after = set(files(common)), set(files(wanted))
within = {path for path in before | after | held if path.startswith(plugin) and not SKIP.intersection(path.split("/"))}
changed = sorted({path for path in before | after if not path.startswith(plugin) and not path.endswith("Cargo.lock") and not same(common + "/" + path, wanted + "/" + path)} | within)
other = [path for path in sorted(within) if path in held and not path.endswith("Cargo.lock") and not same(base + "/" + path, common + "/" + path) and not same(base + "/" + path, wanted + "/" + path)]
shutil.rmtree(out, ignore_errors=True)
os.makedirs(tree)
listed, merged, removed, conflicts = [], [], [], []
for path in changed:
    ours, old, new = base + "/" + path, common + "/" + path, wanted + "/" + path
    if path.startswith(plugin):
        if path not in after:
            removed.append(path)
        elif not same(ours, new):
            place(path, open(new, "rb").read())
            listed.append(path)
        continue
    if path not in after:
        if path in held:
            (removed if same(ours, old) else conflicts).append(path if same(ours, old) else path + "  (removed in 1223e, but the base has another version)")
        continue
    if same(ours, new):
        continue
    if not os.path.isfile(ours) and path not in before or same(ours, old):
        place(path, open(new, "rb").read())
    elif not os.path.isfile(ours):
        conflicts.append(path + "  (changed in 1223e, but missing in the base)")
        continue
    elif path not in before:
        conflicts.append(path + "  (added in 1223e, but the base already has another file there)")
        continue
    else:
        data, clash = merge(ours, old, new)
        place(path, data)
        merged.append(path)
        lost = [line for line in added(old, ours) + added(old, new) if line not in data] if not clash else []
        if lost:
            sys.exit("[1223e] the merge of %s lost what one side added: %r" % (path, lost[:3]))
        if clash:
            conflicts.append(path)
            continue
    listed.append(path)
open(out + "/list.txt", "w", encoding="utf8").write("".join(path + "\n" for path in sorted(listed + removed)))
print("[1223e] %d files: %d BIM, %d others, %d removed; %d merged onto the base" % (len(listed) + len(removed), sum(path.startswith(plugin) for path in listed), sum(not path.startswith(plugin) for path in listed), len(removed), len(merged)))
for path in other:
    print("[1223e] the base has its own version, replaced by ~/.frz/bim-1223e:", path)
for path in merged:
    print("[1223e] merged:", path)
if conflicts:
    sys.exit("[1223e] changes that do not fit the base, overlay not usable:\n" + "\n".join(conflicts))
