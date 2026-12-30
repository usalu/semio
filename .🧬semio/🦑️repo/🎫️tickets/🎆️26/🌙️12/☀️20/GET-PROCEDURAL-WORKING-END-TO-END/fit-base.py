"""🧩️ Finds the smallest set of live files that makes a patch stack fit an older complete capture: starts from the capture, and whenever a patch is refused in a file whose live version differs, takes the live version of that file and starts again. Prints the files taken and any patch that still does not fit. Usage: python3 fit-base.py <b|c|d> <capture> <list file to write>"""
import os, re, shutil, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
stack, capture, target = sys.argv[1], sys.argv[2], sys.argv[3]
folders = {"2d": "generation2d-next", "3d": "generation3d-next", "flow": "flow-extensions-next"}
script = open(os.path.join(here, "generation3d-next", f"apply-{stack}.sh"), encoding="utf-8").read()
rows = re.search(rf'^PATCHES_{stack.upper()}="\n(.*?)^"', script, re.S | re.M).group(1).split()
patches = [path for row in rows for kind, name in [row.rstrip("?").split(":")] for path in [os.path.join(here, folders[kind], name + ".patch")] if os.path.exists(path)]
touched = {path: sorted({re.sub(r"\t.*", "", line[4:].rstrip("\n")).split("/", 1)[1] for line in open(path, encoding="utf-8", errors="replace") if re.match(r"(\+\+\+|---) [^/\n]+/", line)}) for path in patches}


def read(base, file):
    try:
        with open(os.path.join(base, file), "rb") as source:
            return source.read()
    except OSError:
        return None


taken, stuck = set(), {}
while True:
    work, again = tempfile.mkdtemp(), False
    for file in {file for files in touched.values() for file in files}:
        content = read(root if file in taken else capture, file)
        if content is not None:
            os.makedirs(os.path.dirname(os.path.join(work, file)) or work, exist_ok=True)
            open(os.path.join(work, file), "wb").write(content)
    for path in patches:
        if path in stuck:
            continue
        done = subprocess.run(["patch", "-p1", "-f", "-F0", "-E", "--dry-run", "-i", path], cwd=work, capture_output=True, text=True, errors="replace")
        if done.returncode == 0:
            subprocess.run(["patch", "-p1", "-f", "-F0", "-E", "--no-backup-if-mismatch", "-i", path], cwd=work, capture_output=True)
            continue
        current, failed = None, set()
        for line in done.stdout.splitlines():
            named = re.match(r"patching file '?(.*?)'?$", line)
            current = named.group(1) if named else current
            if re.search(r"hunks? (failed|ignored)|No file to patch|FAILED", line):
                failed.add(current)
        fresh = {file for file in touched[path] if file not in taken and read(root, file) != read(capture, file) and (not failed - {None} or file in failed or read(capture, file) is None)}
        if fresh:
            taken |= fresh
            again = True
        else:
            stuck[path] = sorted(str(file) for file in failed)
        break
    else:
        shutil.rmtree(work)
        break
    shutil.rmtree(work)
open(target, "w", encoding="utf-8").write("".join(file + "\n" for file in sorted(taken)))
print(f"{len(patches) - len(stuck)} of {len(patches)} patches fit; {len(taken)} live file(s) taken")
print("\n".join("  live " + file for file in sorted(taken)))
print("\n".join(f"  STUCK {os.path.basename(path)}: {files}" for path, files in stuck.items()))
