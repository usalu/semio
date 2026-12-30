"""🧹️ Lists `.orig`, `.rej` and `.n` files and emptied files beside every file of the backups under `🗑️generated/*-before` (read with tarfile: `tar tf` escapes emoji names)."""
import glob, os, sys, tarfile, time

ticket = os.path.dirname(os.path.abspath(sys.argv[0]))
names = {name for archive in glob.glob(ticket + "/🗑️generated/*-before/files.tar") for name in tarfile.open(archive).getnames()}
found = 0
for name in sorted(names):
    for suffix in (".orig", ".rej", ".n"):
        if os.path.exists(name + suffix):
            found += 1
            print("left", time.strftime("%d %b %H:%M", time.localtime(os.path.getmtime(name + suffix))), name + suffix)
    if os.path.isfile(name) and os.path.getsize(name) == 0:
        found += 1
        print("empty", name)
print(f"{len(names)} files checked, {found} findings")
