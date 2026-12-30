#!/usr/bin/python3 -I
"""🔀️ Lays out base, ours, theirs and the merge of one file the lossy commit changed: merge.py <work folder> <label> <path> [lossy good]."""
import os, shutil, subprocess, sys

work, label, path = sys.argv[1:4]
lossy, good = sys.argv[4:6] if len(sys.argv) > 4 else ("95907161be5", "53df9fd9c7c")
folder = f"{work}/{label}"
os.makedirs(folder, exist_ok=True)
for name, commit in (("base", lossy), ("theirs", good)):
    open(f"{folder}/{name}", "wb").write(subprocess.run(["git", "cat-file", "blob", f"{commit}:{path}"], stdout=subprocess.PIPE, check=True).stdout)
shutil.copyfile(path, f"{folder}/ours")
merged = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "today", "-L", lossy, "-L", good, f"{folder}/ours", f"{folder}/base", f"{folder}/theirs"], stdout=subprocess.PIPE)
open(f"{folder}/merged", "wb").write(merged.stdout)
open(f"{folder}/path", "w").write(path)
print(label, merged.returncode, "conflicts")
