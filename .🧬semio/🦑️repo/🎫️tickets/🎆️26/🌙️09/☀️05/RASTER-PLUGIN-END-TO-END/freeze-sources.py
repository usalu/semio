"""🧊️ Clones the source folders that Rust builds read into a folder outside the replicated tree, so that a long build sees one unchanging state. Usage: freeze-sources.py <checkout> <new folder>"""
import ctypes, os, shutil, sys

SOURCE, TARGET = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
SKIP = {".git", ".🧬semio", ".nx", ".cache", ".attempts", ".exit", ".boot-recovery-guards", "node_modules", "w", "--help", "fill.jsonl"}
clone = ctypes.CDLL(None, use_errno=True).clonefile
assert TARGET.startswith("/private/tmp/") and not os.path.exists(TARGET), "the folder must be new and below /private/tmp"
assert shutil.disk_usage("/System/Volumes/Data").free > 15 << 30, "less than 15 GiB free"
os.makedirs(TARGET)
for name in sorted(os.listdir(SOURCE)):
    if name in SKIP or name.startswith("--"):
        continue
    if clone(f"{SOURCE}/{name}".encode(), f"{TARGET}/{name}".encode(), 1):
        raise OSError(ctypes.get_errno(), name)
print("frozen", TARGET, len(os.listdir(TARGET)), "entries")
