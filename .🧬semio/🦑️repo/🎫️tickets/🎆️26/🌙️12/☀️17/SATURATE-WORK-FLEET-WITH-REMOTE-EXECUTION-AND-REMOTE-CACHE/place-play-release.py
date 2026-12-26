"""Places one family of an exported play release into its GitHub Pages checkout.

usage: place-play-release.py <export folder> <family> <pages checkout> [--apply]

Checks every exported file against the manifest digests of the cohort, refuses a checkout with local changes or a foreign CNAME,
reports what would be added, changed and removed, and with --apply mirrors the family. `.git` is never touched and nothing is committed.
"""
import hashlib, json, os, shutil, subprocess, sys

export, family, target = sys.argv[1:4]
apply = "--apply" in sys.argv
source = os.path.join(export, family)
LIMIT = 100 * 1024 * 1024


def sha(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def tree(root):
    found = {}
    for base, folders, files in os.walk(root):
        folders[:] = [f for f in folders if not (base == root and f == ".git")]
        for name in files:
            path = os.path.join(base, name)
            found[os.path.relpath(path, root)] = path
    return found


cohort_path = os.path.join(export, "🔣️cohort.json")
cohort = json.load(open(cohort_path))
page = next(row for row in cohort["pages"] if row["family"] == family)
new = tree(source)
manifest_name, manifest = next((n, json.load(open(p))) for n, p in new.items() if n.endswith(".json") and os.sep not in n and sha(p) == page["manifestSha256"])
rows = {row["path"]: row for row in manifest["files"]}
bad = [n for n, row in rows.items() if n not in new or os.path.getsize(new[n]) != row["bytes"] or sha(new[n]) != row["sha256"]]
extra = sorted(set(new) - set(rows) - {manifest_name})
if bad or extra:
    sys.exit(f"export does not match its manifest: {bad[:5]} extra {extra[:5]}")
large = [n for n, p in new.items() if os.path.getsize(p) > LIMIT]
if large:
    sys.exit(f"files above the 100 MiB limit of GitHub: {large}")
if not os.path.isdir(os.path.join(target, ".git")):
    sys.exit("the target is no git checkout")
dirty = subprocess.run(["git", "-C", target, "status", "--porcelain"], capture_output=True, text=True, check=True).stdout.strip()
if dirty:
    sys.exit("the target has local changes:\n" + dirty[:800])
host = open(new["CNAME"]).read().strip()
if host != open(os.path.join(target, "CNAME")).read().strip():
    sys.exit(f"CNAME differs: {host}")
old = {n: p for n, p in tree(target).items() if os.path.basename(n) != ".DS_Store"}
added = sorted(set(new) - set(old))
removed = sorted(set(old) - set(new))
changed = sorted(n for n in set(new) & set(old) if sha(new[n]) != sha(old[n]))
total = sum(os.path.getsize(p) for p in new.values())
print(f"cohort {sha(cohort_path)} family {family} host {host} files {len(new)} bytes {total}")
print(f"added {len(added)} changed {len(changed)} removed {len(removed)}")
for label, names in (("+", added), ("~", changed), ("-", removed)):
    for name in names[:12]:
        print(label, name)
if not apply:
    sys.exit(0)
for name in removed:
    os.remove(old[name])
for name in added + changed:
    path = os.path.join(target, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    shutil.copyfile(new[name], path)
for base, folders, files in os.walk(target, topdown=False):
    if os.sep + ".git" not in base[len(target):] and base != target and not os.listdir(base):
        os.rmdir(base)
wrong = [n for n, row in rows.items() if sha(os.path.join(target, n)) != row["sha256"]]
if wrong:
    sys.exit(f"placed files differ: {wrong[:5]}")
print("placed and verified")
