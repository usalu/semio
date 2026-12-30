"""🧩️ Applies the patches of `ports/<folder>` in the given order in a private folder and then replaces all files within milliseconds, schemas first and the mesh gate last; refuses between :50 and :56, on any reject, on broken JSON and when a live file changed meanwhile. Usage: apply-at-once.py <gate version> <folder>..."""
import glob, json, os, re, shutil, subprocess, sys, tarfile, tempfile, time

ticket = os.path.dirname(os.path.abspath(sys.argv[0]))
version, folders = sys.argv[1], sys.argv[2:]
if 50 <= time.localtime().tm_min <= 56:
    sys.exit("refused: between :50 and :56")
patches = [path for folder in folders for path in sorted(glob.glob(f"{ticket}/ports/{folder}/*.patch"))]
text = "".join(open(path, encoding="utf8").read() for path in patches)
gone = sorted(set(re.findall(r'^--- "?a/(.*?)"?(?:\t.*)?\n\+\+\+ /dev/null', text, re.M)))
if any("/🧪️tests/" not in name for name in gone):
    sys.exit("refused: a patch deletes a file that is no test")
files = sorted(set(re.findall(r'^\+\+\+ "?b/(.*?)"?(?:\t.*)?$', text, re.M)))
backup = f"{ticket}/🗑️generated/{folders[0]}-before"
os.makedirs(backup, exist_ok=True)
with tarfile.open(backup + "/files.tar", "w") as archive:
    for name in files + gone:
        if os.path.isfile(name):
            archive.add(name)
work, before = tempfile.mkdtemp(), {}
try:
    for name in files + gone:
        if os.path.isfile(name):
            os.makedirs(os.path.dirname(f"{work}/{name}"), exist_ok=True)
            shutil.copy2(name, f"{work}/{name}")
            before[name] = open(name, "rb").read()
    for path in patches:
        run = subprocess.run(["patch", "-p1", "-N", "-F0", "-E", "-s", "--no-backup-if-mismatch", "-i", os.path.abspath(path)], cwd=work, capture_output=True, text=True)
        if run.returncode:
            sys.exit("refused: " + run.stdout[-600:])
    for name in files:
        if name.endswith(".json"):
            json.load(open(f"{work}/{name}", encoding="utf8"))
    gate = [name for name in files if name.endswith("🕸️mesh/🟨️.mjs")]
    if gate and f"meshGateVersionV1={version};" not in open(f"{work}/{gate[0]}", encoding="utf8").read():
        sys.exit("refused: another gate version")
    order = sorted(files, key=lambda name: (name in gate, not name.endswith(".json"), name in before, name))
    for name in order:
        os.makedirs(os.path.dirname(name), exist_ok=True)
        shutil.copy2(f"{work}/{name}", name + ".n")
        if name in before:
            os.chmod(name + ".n", os.stat(name).st_mode)
    changed = [name for name in before if open(name, "rb").read() != before[name]]
    if changed:
        for name in order:
            os.unlink(name + ".n")
        sys.exit(f"refused: changed meanwhile {changed}")
    began = time.time()
    for name in order:
        os.replace(name + ".n", name)
    for name in gone:
        if name in before and not os.path.exists(f"{work}/{name}"):
            os.unlink(name)
    print(len(order), "files in", round((time.time() - began) * 1000, 1), "ms")
finally:
    shutil.rmtree(work)
