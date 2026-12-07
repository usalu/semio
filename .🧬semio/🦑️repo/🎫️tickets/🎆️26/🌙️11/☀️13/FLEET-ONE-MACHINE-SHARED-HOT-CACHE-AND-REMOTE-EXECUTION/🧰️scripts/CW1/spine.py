import os, sys, shutil
live, stage, out = [os.path.realpath(p) for p in sys.argv[1:4]]
assert out.startswith("/Users/ueli/semio-wave-sp/1206/CW1/"), out
tree = os.path.join(stage, "tree")
files = []
for base, _, names in os.walk(tree):
    for name in names:
        files.append(os.path.relpath(os.path.join(base, name), tree))
shutil.rmtree(out, ignore_errors=True)
def spine(rel_dir):
    parts = rel_dir.split(os.sep) if rel_dir else []
    cur_live, cur_out = live, out
    os.makedirs(out, exist_ok=True)
    for i in range(len(parts) + 1):
        keep = parts[i] if i < len(parts) else None
        for entry in sorted(os.listdir(cur_live)):
            if entry == keep:
                continue
            dest = os.path.join(cur_out, entry)
            if not os.path.lexists(dest):
                os.symlink(os.path.join(cur_live, entry), dest)
        if keep is None:
            break
        cur_live = os.path.join(cur_live, keep)
        cur_out = os.path.join(cur_out, keep)
        os.makedirs(cur_out, exist_ok=True)
for rel in files:
    d = os.path.dirname(rel)
    parts = d.split(os.sep)
    cur_live, cur_out = live, out
    os.makedirs(out, exist_ok=True)
    for i in range(len(parts) + 1):
        keep = parts[i] if i < len(parts) else None
        if os.path.isdir(cur_live):
            for entry in sorted(os.listdir(cur_live)):
                dest = os.path.join(cur_out, entry)
                if entry != keep and not os.path.lexists(dest):
                    os.symlink(os.path.join(cur_live, entry), dest)
        if keep is None:
            break
        cur_live = os.path.join(cur_live, keep)
        cur_out = os.path.join(cur_out, keep)
        if os.path.islink(cur_out):
            os.unlink(cur_out)
        os.makedirs(cur_out, exist_ok=True)
    assert os.path.realpath(os.path.dirname(os.path.join(out, rel))).startswith(out)
    dest = os.path.join(out, rel)
    if os.path.islink(dest):
        os.unlink(dest)
    assert not os.path.islink(dest) and os.path.realpath(os.path.dirname(dest)).startswith(out)
    shutil.copyfile(os.path.join(tree, rel), dest)
print(len(files), "files overlaid at", out)
