"""🧽️ Records fixes made directly in the build copy as `batch-wiring.patch`, the last patch of the batch: absorb.py <copy> [extra repo-relative path…]"""
import difflib, os, re, sys, tempfile
T = os.path.dirname(os.path.abspath(__file__)); copy = os.path.abspath(sys.argv[1]); target = os.path.join(T, "batch-wiring.patch")
scope = {"__file__": os.path.join(T, "land-batch.py"), "__name__": "batch"}
exec(compile(open(scope["__file__"], encoding="utf8").read().rsplit("main(sys.argv", 1)[0], "land-batch", "exec"), scope)
paths = set(sys.argv[2:]) | scope["names"](target)
scope["STEPS"].remove("batch-wiring.patch")
read = lambda path: open(path, encoding="utf8").read() if os.path.isfile(path) else ""
with tempfile.TemporaryDirectory() as patched:
    known = scope["build"](patched); paths |= set(known); text = []
    for name in sorted(paths):
        base = os.path.join(patched, name); old = read(base if name in known else os.path.join(scope["ROOT"], name))
        new = read(os.path.join(copy, name))
        if old == new or name.endswith(("Cargo.lock", ".png", ".pdf")): continue
        text.append("".join(difflib.unified_diff(old.splitlines(True), new.splitlines(True), "a/" + name if old else "/dev/null", "b/" + name if new else "/dev/null"))); print("absorbed", name[-110:])
    open(target, "w", encoding="utf8").write("".join(text))
