import hashlib, os, shutil, sys, time
ROOT = "/Users/ueli/Documents/semio"
LOST = f"{ROOT}/.cache/f/lost"
T = os.path.dirname(os.path.abspath(__file__))
LOG = f"{T}/🗑️generated/restore-displaced-b.log"
APPLY = "--apply" in sys.argv
SINCE = time.mktime((2026, 12, 14, 9, 50, 0, 0, 0, -1))
SLACK = 120

def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

def log(line):
    with open(LOG, "a", encoding="utf8") as f:
        f.write(line + "\n")

best = {}
for name in os.listdir(LOST):
    directory = os.path.join(LOST, name)
    try:
        birth = os.stat(directory).st_birthtime
        head_ms = int(name.split("-")[0])
    except (OSError, ValueError):
        continue
    if birth < SINCE:
        continue
    for base, _, files in os.walk(directory):
        for file in files:
            lost = os.path.join(base, file)
            rel = os.path.relpath(lost, directory)
            if rel not in best or birth > best[rel][0]:
                best[rel] = (birth, head_ms, lost)

log(f"# {time.strftime('%F %T')} {'APPLY' if APPLY else 'DRY-RUN'} candidates={len(best)}")
restored, skipped = [], []
for rel, (birth, head_ms, lost) in sorted(best.items()):
    live = os.path.join(ROOT, rel)
    def skip(reason):
        skipped.append((rel, reason)); log(f"SKIP {reason} {rel}")
    if not os.path.isfile(live) or os.path.islink(live): skip("live-missing-or-not-file"); continue
    lstat, vstat = os.stat(lost), os.stat(live)
    if lstat.st_mtime * 1000 <= head_ms: skip("lost-copy-not-newer-than-head"); continue
    if vstat.st_mtime > birth + SLACK: skip("live-edited-after-displacement"); continue
    before, lost_sha = sha(live), sha(lost)
    if before == lost_sha: skip("already-equal"); continue
    if not APPLY:
        restored.append(rel); log(f"WOULD-RESTORE {rel} live={before[:12]} lost={lost_sha[:12]}"); continue
    if os.stat(live).st_mtime != vstat.st_mtime or sha(live) != before: skip("live-changed-during-run"); continue
    temp = live + ".restore-displaced.tmp"
    shutil.copyfile(lost, temp)
    shutil.copymode(live, temp)
    if sha(temp) != lost_sha: os.unlink(temp); skip("copy-verify-failed"); continue
    os.utime(temp, (lstat.st_atime, lstat.st_mtime))
    os.replace(temp, live)
    after = sha(live)
    restored.append(rel); log(f"RESTORED {rel} before={before[:12]} after={after[:12]} lost={lost_sha[:12]}")

log(f"# restored={len(restored)} skipped={len(skipped)}")
print(f"restored={len(restored)} skipped={len(skipped)}")
if APPLY:
    with open(f"{T}/restored-displaced-files-dec14-b.md", "w", encoding="utf8") as f:
        f.write("# Restored displaced files Dec 14\n\n" + "\n".join(f"- `{r}`" for r in restored) + "\n\n# Skipped\n\n" + "\n".join(f"- `{r}`: {why}" for r, why in skipped) + "\n")
