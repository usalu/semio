"""🧱️ Builds wave5.patch (round two, PDF code only) on live + wave 4: stack-wave5.py. wave5.patch is everything; wave5-stepN.patch are the compile steps (slice A with the batching, slice B, slice C resolved against B, then the raw media route once it exists). The base is the live tree with wave4.patch (applied here if it has not landed), never the diagnostic. Patches apply without fuzz; then the shared patches the note session lands are tried on top, in a scratch copy only, to see that both still stack."""
import difflib, glob, os, re, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7))
W = os.path.join(T, "🗑️generated", "wave5-stage"); WAVE4 = os.path.join(T, "WAVE-4", "integrated", "wave4.patch")
def found(folder, pattern): return sorted(glob.glob(os.path.join(T, "WAVE-4", folder, pattern)))
STEPS = [found("large-pages", "2-pdf-*.patch") + found("large-pages", "3a-v2-*.patch"), found("large-pages", "3b-*.patch"), found("large-pages", "3c-after-3b-*.patch")]
patches = [p for step in STEPS for p in step]
RAW_SHARED = found("large-edits", "raw-route-shared.patch"); RAW = found("large-edits", "raw-media-route.patch")
NOTE_SET = os.environ.get("NOTE_SET", "/private/tmp/claude-501/s/656587199753/scratchpad/round2/set")
def names(path):
    hits = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(path, encoding="utf8", errors="replace").read().split("\n"))
    return {m.group(1).strip('"') for m in hits if m and m.group(1) != "/dev/null" and "/" in m.group(1)}
def patch(tree, path, *flags):
    return subprocess.run(["patch", "-p1", "-F0", "--batch", "--no-backup-if-mismatch", *flags, "-d", tree], stdin=open(path, "rb"), capture_output=True, text=True, errors="replace")
def copy_of(tree, paths):
    for n in paths:
        if os.path.isfile(os.path.join(ROOT, n)) and not os.path.exists(os.path.join(tree, n)): os.makedirs(os.path.dirname(os.path.join(tree, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(tree, n))
shutil.rmtree(W, ignore_errors=True)
paths = set(names(WAVE4)).union(*(names(p) for p in patches))
base = os.path.join(W, "base"); copy_of(base, paths); os.makedirs(base, exist_ok=True)
landed = subprocess.run([sys.executable, os.path.join(HERE, "wave4-landed.py"), base]).returncode == 0
if not landed:
    r = patch(base, WAVE4, "--forward")
    if r.returncode: sys.exit("wave4.patch does not apply to the live tree: " + r.stdout[-2000:])
print("base: live tree", "with wave 4 landed" if landed else "plus wave4.patch", "- diagnostic not included")
shutil.copytree(base, os.path.join(W, "stage"))
failed = []
for number, step in enumerate(STEPS, 1):
    for p in step:
        r = patch(os.path.join(W, "stage"), p, "--forward")
        print("OK  " if r.returncode == 0 else "FAIL", os.path.relpath(p, T), "" if r.returncode == 0 else r.stdout)
        if r.returncode: failed.append(p)
    shutil.copytree(os.path.join(W, "stage"), os.path.join(W, f"step{number}"))
if failed: sys.exit("conflicts: resolve before writing the patch")
def read(side, n):
    p = os.path.join(W, side, n)
    return open(p, "rb").read().decode("latin-1") if os.path.isfile(p) else None
def lines(t): return [l for l in re.split(r"(?<=\n)", t or "") if l]
def difference(before, after, name):
    every = set()
    for side in (before, after):
        for d, _, fs in os.walk(os.path.join(W, side)):
            every |= {os.path.relpath(os.path.join(d, f), os.path.join(W, side)) for f in fs if not f.endswith((".rej", ".orig"))}
    parts = []; count = 0
    for n in sorted(every):
        x, y = read(before, n), read(after, n)
        if x == y: continue
        count += 1; u = n.encode().decode("latin-1"); assert len(os.path.join(ROOT, n)) <= 256, n
        d = difflib.unified_diff(lines(x), lines(y), f"a/{u}" if x is not None else "/dev/null", f"b/{u}" if y is not None else "/dev/null")
        parts.append("".join(l if l.endswith("\n") else l + "\n\\ No newline at end of file\n" for l in d))
    open(os.path.join(HERE, name), "w", encoding="latin-1", newline="").write("".join(parts))
    print(name + ":", count, "files")
for old in glob.glob(os.path.join(HERE, "wave5-step*.patch")): os.remove(old)
difference("base", "stage", "wave5.patch")
for number in range(1, len(STEPS) + 1):
    difference("base" if number == 1 else f"step{number - 1}", f"step{number}", f"wave5-step{number}.patch")
import json
def whole(path):
    return open(path, encoding="utf8").read().split("\n") if os.path.isfile(path) else []
staged = sorted(os.path.relpath(os.path.join(d, f), NOTE_SET) for d, _, fs in os.walk(NOTE_SET) for f in fs if os.path.relpath(d, NOTE_SET).split(os.sep)[0] != "base" and not (d == NOTE_SET and f in ("apply.py", "README.md")))
if not staged: print("note set not readable, chain and note-set-lines.json left as they were:", NOTE_SET); sys.exit(0)
def added_and_removed(path):
    target = None; added, removed = {}, {}
    for line in open(path, encoding="utf8").read().split("\n"):
        if line.startswith("+++ "): target = re.sub(r"^b/", "", line[4:].split("\t")[0].strip().strip('"'))
        elif target and line.startswith("+") and len(line[1:].strip()) >= 4: added.setdefault(target, []).append(line[1:].strip())
        elif target and line.startswith("-") and not line.startswith("--- "): removed.setdefault(target, []).append(line[1:].strip())
    return added, removed
shared_added, shared_removed = {}, {}
for p in RAW_SHARED: shared_added, shared_removed = added_and_removed(p)
needed = {}
for n in staged:
    before = {l.strip() for l in whole(os.path.join(NOTE_SET, "base", n))}
    needed[n] = sorted({l.strip() for l in whole(os.path.join(NOTE_SET, n)) if len(l.strip()) >= 4} - before - set(shared_removed.get(n, [])))
    later = os.path.join(os.path.dirname(NOTE_SET), "hydrate-loop", n)
    if os.path.isfile(later): needed[n] = sorted(set(needed[n]) & {l.strip() for l in whole(later)})
json.dump({"files": staged, "needed": needed}, open(os.path.join(HERE, "note-set-lines.json"), "w", encoding="utf8"), ensure_ascii=False)
if RAW:
    chain = os.path.join(W, "chain"); shutil.copytree(os.path.join(W, "base"), chain)
    copy_of(chain, set(staged).union(*(names(p) for p in RAW_SHARED + RAW)))
    stale = [n for n in staged if whole(os.path.join(NOTE_SET, "base", n)) != whole(os.path.join(chain, n)) and whole(os.path.join(NOTE_SET, n)) != whole(os.path.join(chain, n))]
    print("note set:", len(staged), "files;", len(stale), "whose base differs from live + wave 4", stale[:3])
    for n in staged:
        os.makedirs(os.path.dirname(os.path.join(chain, n)), exist_ok=True); shutil.copyfile(os.path.join(NOTE_SET, n), os.path.join(chain, n))
    for p in [os.path.join(HERE, "wave5.patch")] + RAW_SHARED:
        if p in RAW_SHARED and patch(chain, p, "-R", "--forward", "--dry-run").returncode == 0: print("chain: already in the set", os.path.basename(p)); continue
        r = patch(chain, p, "--forward")
        print("chain:", "OK  " if r.returncode == 0 else "FAIL", os.path.basename(p), "" if r.returncode == 0 else " | ".join(l for l in r.stdout.splitlines() if "FAIL" in l or "atching" in l)[-900:])
        if r.returncode: sys.exit("the chain does not stack")
    shutil.copytree(chain, os.path.join(W, "before-raw"))
    for p in RAW:
        r = patch(chain, p, "--forward")
        print("chain:", "OK  " if r.returncode == 0 else "FAIL", os.path.basename(p), "" if r.returncode == 0 else r.stdout[-1500:])
        if r.returncode: sys.exit("the chain does not stack")
    difference("before-raw", "chain", "wave5-raw.patch")
