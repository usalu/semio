"""🔭️ Read-only list of what the live tree changed since a given time and the playground copy ~/.rb/pg does not have yet,
marked by whether the tested copy ~/.rb/rm already holds the live version.
Usage (repo root): python3 -I <this file> <epoch seconds of the last cut>"""
import os, sys, time

since = float(sys.argv[1])
home = os.path.expanduser("~/.rb")
SKIPPED = {"node_modules", "target", "🗑️generated", ".cache", "__pycache__", "dist", ".git"}


def read(path):
    try:
        with open(path, "rb") as handle:
            return handle.read().replace(b"\r\n", b"\n")
    except (FileNotFoundError, NotADirectoryError):
        return None


rows = []
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, entries in os.walk(top):
        names[:] = [name for name in names if name not in SKIPPED]
        for name in entries:
            path = os.path.join(directory, name)
            if not name.endswith((".rs", ".toml", ".wit", ".json", ".ts", ".tsx", ".semio", ".js")) or name == "🛂️.descriptor.semio" or os.path.islink(path) or os.path.getmtime(path) <= since:
                continue
            content = read(path)
            if content == read(os.path.join(home, "pg", path)):
                continue
            rows.append((os.path.getmtime(path), "rm=live" if content == read(os.path.join(home, "rm", path)) else "rm-old ", "new " if read(os.path.join(home, "pg", path)) is None else "mod ", path))
for mtime, tested, kind, path in sorted(rows):
    print(time.strftime("%H:%M", time.localtime(mtime)), tested, kind, path)
print(len(rows), "files")
