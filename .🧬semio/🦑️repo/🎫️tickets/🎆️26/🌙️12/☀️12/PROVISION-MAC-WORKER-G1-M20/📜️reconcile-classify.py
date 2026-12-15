"""🧮 Classifies every local version the join displaced (`.cache/f/lost/`, the preserved copy) and every pre-join local delete against the synced checkout, the fleet blob store and git history.

Verdicts: `contained` (the checkout already holds it), `fleet-version` (the store has published this content), `history-version` (a commit of HEAD's history has this blob), `local-work` (content nobody else has: merge it), and for deletes `delete-*`.
"""
import hashlib, json, os, subprocess, sys, urllib.parse, zlib

worktree = "/Users/ueli/Documents/semio"
store = "/Volumes/semio-store/v1/blobs"
ticket, preserved, out = sys.argv[1:4]
generated = os.path.join(ticket, "🗑️generated")
lost = os.path.join(worktree, ".cache/f/lost")
excluded = (".git/", ".cache/", os.path.relpath(ticket, worktree) + "/")


def sha(file):
    with open(file, "rb") as handle: return hashlib.sha256(handle.read()).hexdigest()


def checkout(path):
    file = os.path.join(worktree, path)
    return sha(file) if os.path.isfile(file) and not os.path.islink(file) else None


own = {json.loads(line).get("sha256") for name in sorted(os.listdir("/Volumes/semio-store/v1/origins/g1-m20/segments")) if not name.startswith(".") for line in open(os.path.join("/Volumes/semio-store/v1/origins/g1-m20/segments", name))}
committed = set(open(os.path.join(generated, "committed-blobs.txt")).read().split())


def in_store(digest): return digest not in own and os.path.exists(os.path.join(store, digest[:2], digest))


versions = {}
for line in open(os.path.join(preserved, "SHA256SUMS.tsv")):
    digest, label, quoted = line.rstrip("\n").split("\t")
    path = urllib.parse.unquote(quoted)
    if path.startswith(excluded): continue
    versions.setdefault(path, {}).setdefault(digest, []).append(("preserved", os.path.join(preserved, quoted if os.path.exists(os.path.join(preserved, quoted)) else path), label))
for hlc in sorted(os.listdir(lost)):
    root = os.path.join(lost, hlc)
    for directory, _, files in os.walk(root):
        for name in files:
            file = os.path.join(directory, name)
            path = os.path.relpath(file, root)
            if path.startswith(excluded) or os.path.islink(file): continue
            versions.setdefault(path, {}).setdefault(sha(file), []).append(("lost", file, hlc))

deletes = []
entries = open(os.path.join(generated, "git-status.z"), "rb").read().split(b"\0")
index = 0
while index < len(entries):
    entry = entries[index].decode("utf-8", "surrogateescape"); index += 1
    if len(entry) < 4: continue
    status, path = entry[:2], entry[3:]
    if status[0] in "RC": index += 1
    if "D" in status and not path.startswith(excluded): deletes.append(path)

paths = sorted(versions)
git = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
files = [source for path in paths for digest, sources in versions[path].items() for source in sources[:1]]
blob_ids = subprocess.run(["git", "--no-optional-locks", "hash-object", "--no-filters", "--stdin-paths"], input="\n".join(f[1] for f in files) + "\n", capture_output=True, text=True, cwd=worktree, env=git, check=True).stdout.split()
in_git = {blob: blob in committed for blob in blob_ids}
blob_of = {f[1]: blob for f, blob in zip(files, blob_ids)}

rows = []
for path in paths:
    current = checkout(path)
    for digest, sources in versions[path].items():
        blob = blob_of[sources[0][1]]
        verdict = "contained" if digest == current else "fleet-version" if in_store(digest) else "history-version" if in_git[blob] else "local-work"
        rows.append({"path": path, "sha256": digest, "verdict": verdict, "checkout": current, "fleetDeleted": current is None, "sources": [[kind, file, note] for kind, file, note in sources]})
for path in deletes:
    current = checkout(path)
    rows.append({"path": path, "sha256": None, "verdict": "delete-applied" if current is None else "delete-pending", "checkout": current, "fleetDeleted": current is None, "sources": []})

json.dump(rows, open(out, "w"), ensure_ascii=False, indent=1)
counts = {}
for row in rows: counts[(row["verdict"], row["fleetDeleted"])] = counts.get((row["verdict"], row["fleetDeleted"]), 0) + 1
for key in sorted(counts): print(key[0], "fleet-absent" if key[1] else "fleet-present", counts[key])
print("paths", len(paths), "deletes", len(deletes))
