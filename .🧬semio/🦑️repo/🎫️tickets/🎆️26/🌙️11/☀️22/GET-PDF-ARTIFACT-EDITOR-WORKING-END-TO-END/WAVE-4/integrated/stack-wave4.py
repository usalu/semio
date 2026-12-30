"""🧱️ Builds wave4.patch from the current live tree: stack-wave4.py [folders to leave out…]. Applies the wave-4 patches without fuzz to copies of the live files, adds the integration's own law, writes the diff. The staged files stay in 🗑️generated/wave4-stage."""
import difflib, glob, os, re, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7))
W = os.path.join(T, "🗑️generated", "wave4-stage"); PDF = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf"; B = PDF + "/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/"
ORDER = ["photos", "large", "merge", "splices", "speed", "recovery", "redaction", "usability", "tests"]
patches = [p for folder in ORDER if folder not in sys.argv[1:] for p in sorted(glob.glob(os.path.join(T, "WAVE-4", folder, "*.patch"))) if "DIAGNOSTIC" not in p and (folder != "merge" or os.path.basename(p).startswith("1-"))]
patches += [p for p in [os.path.join(HERE, "command-limit.patch")] if os.path.isfile(p)]
DIAGNOSTIC = glob.glob(os.path.join(T, "WAVE-4", "large", "*DIAGNOSTIC.patch"))
def names(path):
    found = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(path, encoding="utf8", errors="replace").read().split("\n"))
    return {m.group(1).strip('"') for m in found if m and m.group(1) != "/dev/null" and "/" in m.group(1)}
OWN = [B + "🧳️carry-export/🦀️.rs", B + "🔐️protection/🐍️.py"]
paths = sorted(set().union(*(names(p) for p in patches)) | set(OWN))
shutil.rmtree(W, ignore_errors=True)
for side in ("base", "stage"):
    for n in paths:
        if os.path.isfile(os.path.join(ROOT, n)): os.makedirs(os.path.dirname(os.path.join(W, side, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(W, side, n))
failed = []
for p in patches:
    r = subprocess.run(["patch", "-p1", "-F0", "--batch", "--forward", "--no-backup-if-mismatch", "-d", os.path.join(W, "stage")], stdin=open(p, "rb"), capture_output=True, text=True, errors="replace")
    print("OK  " if r.returncode == 0 else "FAIL", os.path.relpath(p, T), "" if r.returncode == 0 else r.stdout)
    if r.returncode: failed.append(p)
if failed: sys.exit("conflicts: resolve before writing the patch")
law = open(os.path.join(HERE, "protection-law.rs"), encoding="utf8").read()
target = os.path.join(W, "stage", OWN[0]); text = open(target, encoding="utf8").read()
if "the_protect_dialog_asks_for_the_passwords" not in text: open(target, "w", encoding="utf8").write(text.rstrip("\n") + "\n\n" + law)
oracle = os.path.join(W, "stage", OWN[1]); os.makedirs(os.path.dirname(oracle), exist_ok=True); shutil.copyfile(os.path.join(HERE, "protection-oracle.py"), oracle)
def read(side, n):
    p = os.path.join(W, side, n)
    return open(p, "rb").read().decode("latin-1") if os.path.isfile(p) else None
def lines(t): return [l for l in re.split(r"(?<=\n)", t or "") if l]
every = set(paths)
for side in ("base", "stage"):
    for d, _, fs in os.walk(os.path.join(W, side)):
        every |= {os.path.relpath(os.path.join(d, f), os.path.join(W, side)) for f in fs if not f.endswith((".rej", ".orig"))}
parts = []; count = 0
for n in sorted(every):
    x, y = read("base", n), read("stage", n)
    if x == y: continue
    count += 1; u = n.encode().decode("latin-1"); assert len(os.path.join(ROOT, n)) <= 256, n
    d = difflib.unified_diff(lines(x), lines(y), f"a/{u}" if x is not None else "/dev/null", f"b/{u}" if y is not None else "/dev/null")
    parts.append("".join(l if l.endswith("\n") else l + "\n\\ No newline at end of file\n" for l in d))
open(os.path.join(HERE, "wave4.patch"), "w", encoding="latin-1", newline="").write("".join(parts))
print("wave4.patch:", count, "files from", len(patches), "patches")
for p in DIAGNOSTIC:
    for n in names(p):
        d = os.path.join(W, "stage", n)
        if not os.path.exists(d): os.makedirs(os.path.dirname(d), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), d)
    r = subprocess.run(["patch", "-p1", "-F0", "--batch", "--forward", "--no-backup-if-mismatch", "-d", os.path.join(W, "stage")], stdin=open(p, "rb"), capture_output=True, text=True, errors="replace")
    if r.returncode: sys.exit("the diagnostic does not stack: " + r.stdout)
    shutil.copyfile(p, os.path.join(HERE, "wave4-diagnostic.patch")); print("wave4-diagnostic.patch stacks on wave4.patch:", len(names(p)), "files")
