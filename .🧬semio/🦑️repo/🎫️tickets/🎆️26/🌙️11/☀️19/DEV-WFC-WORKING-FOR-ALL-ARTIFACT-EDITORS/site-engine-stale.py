"""🧭️ Prints the sources of a built engine that changed, one per line. Usage: site-engine-stale.py <dep-info> <artifact> <record> <checkout>
The record holds the digests of the sources the artifact was built from. Without one it is written from cargo's dep-info, unless a
listed source is newer than the artifact; a fresh dep-info (newer than the record) replaces it."""
import hashlib
import os
import re
import sys

info, artifact, record, checkout = sys.argv[1:]


def digest(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


if not os.path.isfile(artifact):
    print("no artifact")
elif os.path.isfile(record) and not (os.path.isfile(info) and os.path.getmtime(info) > os.path.getmtime(record)):
    with open(record, encoding="utf-8") as handle:
        for line in handle.read().splitlines():
            taken, path = line.split("  ", 1)
            if not os.path.isfile(path) or digest(path) != taken:
                print(os.path.relpath(path, checkout))
elif os.path.isfile(info):
    with open(info, encoding="utf-8") as handle:
        listed = handle.readline().split(": ", 1)[1]
    paths = sorted({p.replace("\\ ", " ") for p in re.split(r"(?<!\\) ", listed.strip()) if p.startswith(checkout + "/")})
    built = os.path.getmtime(artifact)
    newer = [p for p in paths if not os.path.isfile(p) or max(os.stat(p).st_mtime, os.stat(p).st_ctime) > built]
    for path in newer:
        print(os.path.relpath(path, checkout))
    if paths and not newer:
        with open(record, "w", encoding="utf-8") as handle:
            handle.write("".join(f"{digest(p)}  {p}\n" for p in paths))
    elif not paths:
        print("dep-info lists no source")
else:
    print("never recorded")
