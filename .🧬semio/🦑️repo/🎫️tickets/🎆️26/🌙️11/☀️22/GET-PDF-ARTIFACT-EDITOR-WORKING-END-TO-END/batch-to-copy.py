"""🧪️ Puts the second-build batch into a captured source copy so it can be compiled before it lands: batch-to-copy.py <copy>. The replaced files are kept in 🗑️generated/copy-backup."""
import os, shutil, sys, tempfile
T = os.path.dirname(os.path.abspath(__file__)); target = os.path.abspath(sys.argv[1]); keep = os.path.join(T, "🗑️generated", "copy-backup")
scope = {"__file__": os.path.join(T, "land-batch.py"), "__name__": "batch"}
exec(compile(open(scope["__file__"], encoding="utf8").read().rsplit("main(sys.argv", 1)[0], "land-batch", "exec"), scope)
assert os.path.isfile(os.path.join(target, ".snapshot.json"))
with tempfile.TemporaryDirectory() as patched:
    before = scope["build"](patched); written = removed = same = 0
    for name in before:
        new, old = os.path.join(patched, name), os.path.join(target, name)
        if scope["digest"](new) == scope["digest"](old): same += 1; continue
        if os.path.isfile(old):
            os.makedirs(os.path.dirname(os.path.join(keep, name)), exist_ok=True)
            if not os.path.exists(os.path.join(keep, name)): shutil.copy2(old, os.path.join(keep, name))
            os.remove(old)
        if os.path.isfile(new): os.makedirs(os.path.dirname(old), exist_ok=True); shutil.copyfile(new, old); written += 1
        else: removed += 1
print("written", written, "removed", removed, "same", same)
