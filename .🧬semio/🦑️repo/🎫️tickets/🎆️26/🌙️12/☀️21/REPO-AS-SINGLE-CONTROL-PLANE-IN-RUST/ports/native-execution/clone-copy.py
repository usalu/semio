"""🧬 Clones the live tree into an empty folder: python3 -I clone-copy.py <repository> <copy>. Reads only on the live side; tickets stay out except the ports of this ticket."""
import ctypes, os, subprocess, sys
root, copy = sys.argv[1:]
assert not os.path.exists(copy), "the copy exists"
os.chdir(root)
def listed(*words): return subprocess.run(["git", "ls-files", "-z", *words], capture_output=True, check=True).stdout.decode().split("\0")
private = lambda path: any(part == "secrets" or part.startswith(".env") for part in path.split("/"))
kept = lambda path: not path.startswith(".🧬semio/🦑️repo/🎫️tickets/") or "/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/" in path
generated = lambda path: any(part in path for part in ("/🤖️generated/", "/🔤️tokens/", "/🕸️bindings/")) and "/node_modules/" not in path and "/target" not in path
rows = {path for path in listed("-co", "--exclude-standard") if path and kept(path)} | {path for path in listed("-o", "-i", "--exclude-standard", "--", "🧰️framework") if generated(path)}
clone = ctypes.CDLL(None, use_errno=True).clonefile
clone.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
count = 0
for path in sorted(rows):
    if private(path) or os.path.islink(path) or not os.path.isfile(path) or path.endswith((".orig", ".rej")): continue
    os.makedirs(os.path.dirname(f"{copy}/{path}") or copy, exist_ok=True)
    if clone(path.encode(), f"{copy}/{path}".encode(), 0) != 0: sys.exit(f"{path}: {os.strerror(ctypes.get_errno())}")
    count += 1
if os.path.islink("CLAUDE.md"): open(f"{copy}/CLAUDE.md", "wb").write(open("CLAUDE.md", "rb").read())
print("cloned", count)
