"""🧷️ Applies an ordered list of patches to the live tree, all or nothing: `python3 -I apply-verified.py <order.txt> <final.json> <backup folder> [--apply]`.

`final.json` maps every touched path to `{"start": sha256|null, "final": sha256|null}`. Without `--apply` the whole order runs on copies of the files only.
"""
import hashlib, json, os, shutil, subprocess, sys, tarfile, tempfile

order, final, backup, *rest = sys.argv[1:]
patches = [os.path.abspath(line.strip()) for line in open(order, encoding="utf8") if line.strip()]
table = json.load(open(final, encoding="utf8"))
root = os.getcwd()


def digest(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None


def differing(base, key):
    return [path for path, row in table.items() if digest(os.path.join(base, path)) != row[key]]


def run(base):
    for patch in patches:
        done = subprocess.run(["git", "apply", "--whitespace=nowarn", patch], cwd=base, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": os.path.dirname(base)})
        if done.returncode:
            return f"{os.path.basename(patch)}: {done.stderr.strip()[:600]}"
    wrong = differing(base, "final")
    return f"{len(wrong)} files differ from the tested copy: {wrong[:5]}" if wrong else None


def restore():
    for path, row in table.items():
        if row["start"] is None and os.path.isfile(path):
            os.remove(path)
    with tarfile.open(os.path.join(backup, "files.tar")) as tar:
        tar.extractall(root)
    return differing(root, "start")


moved = differing(root, "start")
if moved:
    sys.exit(f"live moved in {len(moved)} files: {moved[:8]}")
with tempfile.TemporaryDirectory(dir=os.environ["COPIES"]) as copy:
    for path, row in table.items():
        if row["start"] is not None:
            os.makedirs(os.path.dirname(os.path.join(copy, path)), exist_ok=True)
            shutil.copy2(path, os.path.join(copy, path))
    fault = run(copy)
    present = {os.path.relpath(os.path.join(folder, name), copy) for folder, _, names in os.walk(copy) for name in names}
    unknown = sorted(present - {path for path, row in table.items() if row["final"] is not None})
if fault:
    sys.exit(f"on the copy: {fault}")
if unknown:
    sys.exit(f"not in the table: {unknown[:8]}")
print(f"copy ok: {len(patches)} patches, {len(table)} files, {sum(row['final'] is None for row in table.values())} deleted, {sum(row['start'] is None for row in table.values())} new")
if rest != ["--apply"]:
    sys.exit(0)
os.makedirs(backup)
with tarfile.open(os.path.join(backup, "files.tar"), "w") as tar:
    for path, row in table.items():
        if row["start"] is not None:
            tar.add(path)
moved = differing(root, "start")
if moved:
    sys.exit(f"live moved while copying: {moved[:8]}")
fault = run(root)
if fault:
    sys.exit(f"{fault}; put back, differing afterwards: {restore()}")
print("applied, every file equals the tested copy")
