"""🧩️ Takes only the changed TypeScript and style files of live folders into the copy, so that running Rust builds there stay valid. Usage (cwd: repository root): python3 -I clone-ts.py <copy> <folder> [<folder> …]"""
import filecmp, os, shutil, sys
copy = os.path.realpath(os.path.expanduser(sys.argv[1])); assert copy.startswith(os.path.expanduser("~/.g/"))
taken = 0
for folder in sys.argv[2:]:
    for here, folders, files in os.walk(folder):
        folders[:] = [name for name in folders if name not in ("node_modules", "dist", "target", "🤖️generated") and not os.path.islink(os.path.join(here, name))]
        for name in files:
            source, target = os.path.join(here, name), os.path.join(copy, here, name)
            if name.endswith((".ts", ".tsx", ".css")) and not (os.path.exists(target) and filecmp.cmp(source, target, False)):
                os.makedirs(os.path.dirname(target), exist_ok=True); shutil.copyfile(source, target); taken += 1
print(taken, "files taken")
