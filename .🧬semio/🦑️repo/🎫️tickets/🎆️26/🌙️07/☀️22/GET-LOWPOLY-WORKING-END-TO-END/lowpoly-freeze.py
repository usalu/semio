"""🧊️ Recreates the frozen Rust copy ~/.lp/src from the live tree as copy-on-write clones. Usage: lowpoly-freeze.py"""
import ctypes
import os

LIVE = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
COPY = os.path.expanduser("~/.lp/src")
SKIPPED = {"node_modules", "target", ".git", ".cache", "dist", ".venv", ".nx", "🎫️tickets", ".test-scratch", ".attempts"}
clonefile = ctypes.CDLL(None, use_errno=True).clonefile
clonefile.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32)

count = 0
for folder, folders, files in os.walk(LIVE):
    folders[:] = [name for name in folders if name not in SKIPPED]
    target = os.path.join(COPY, os.path.relpath(folder, LIVE))
    os.makedirs(target, exist_ok=True)
    for name in files + [name for name in folders if os.path.islink(os.path.join(folder, name))]:
        source, clone = os.path.join(folder, name), os.path.join(target, name)
        if os.path.lexists(clone):
            os.remove(clone)
        if clonefile(os.fsencode(source), os.fsencode(clone), 1) == 0:
            count += 1
print(count)
