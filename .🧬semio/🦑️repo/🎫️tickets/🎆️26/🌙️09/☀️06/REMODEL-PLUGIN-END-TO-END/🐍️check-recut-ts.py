"""🧪️ Read-only rehearsal of the next recut's TypeScript patches: copies only the touched files of a playground copy
into a scratch directory and applies the patches in order. Usage: python3 -I <this> <ticket> <copy> <scratch> <patch>…"""
import os, re, shutil, subprocess, sys

ticket, copy, scratch, names = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
shutil.rmtree(scratch, ignore_errors=True)
os.makedirs(scratch)


def compiled(path):
    name = os.path.basename(path)
    return name.endswith((".rs", ".toml", ".lock", ".wit")) or (name.endswith(".json") and name not in ("package.json", "📋️project.json") and not name.startswith("tsconfig"))


def sections(text):
    current = []
    for line in text.split("\n"):
        starts = line.startswith("diff ") or (line.startswith("--- ") and any(row.startswith("+++ ") for row in current))
        if starts and any(row.startswith("+++ ") for row in current):
            yield current
            current = []
        current.append(line)
    if any(row.startswith("+++ ") for row in current):
        yield current


for name in names:
    with open(os.path.join(ticket, name), "rb") as handle:
        text = handle.read().decode().replace("\r\n", "\n")
    results = {"applies": [], "already": [], "FAILS": []}
    for section in sections(text):
        target = next(row for row in section if row.startswith("+++ "))[4:].split("\t")[0].split("/", 1)[1]
        if compiled(target):
            continue
        local = os.path.join(scratch, target)
        source = os.path.join(copy, target)
        if not os.path.exists(local) and os.path.exists(source):
            os.makedirs(os.path.dirname(local), exist_ok=True)
            with open(source, "rb") as handle, open(local, "wb") as out:
                out.write(handle.read().replace(b"\r\n", b"\n"))
        body = "\n".join(section).rstrip("\n") + "\n"
        command = ["/usr/bin/patch", "-p1", "-f", "-d", scratch, "--no-backup-if-mismatch", "-r", "-"]
        run = lambda extra: subprocess.run(command + extra, input=body.encode(), capture_output=True).returncode == 0
        if run(["--dry-run", "-R"]):
            results["already"].append(target)
        elif run(["--dry-run", "-N"]):
            run(["-N"])
            results["applies"].append(target)
        else:
            results["FAILS"].append(target)
    print(f"== {name}: " + ", ".join(f"{len(paths)} {key}" for key, paths in results.items()))
    for key in ("FAILS", "already"):
        for path in results[key]:
            print(f"   {key}: {path}")
