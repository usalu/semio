"""🔀️ Converges this offline replica (HEAD = last synced archivist commit) with the fleet's newer commit without git working-tree commands.

Remote-only changes are applied, both-side changes are merged three-way (clean merges written, conflicts keep the local file and are listed),
delete/modify collisions keep the local file and are listed. A local file last written before --stale-before=<epoch> (the moment the replica
stopped) only holds fleet state the remote supersedes, so the remote side wins there. Every remaining conflict gets a numbered review bundle
(local, base, remote, diff3 merge) under --review=<dir>. Usage: python3 converge-offline-replica.py <remote-rev> <report.json> [--apply] [--stale-before=<epoch>] [--review=<dir>]
"""
import json, os, subprocess, sys, tempfile

def git(*args, data=None):
    return subprocess.run(["git", "-c", "core.quotepath=off", *args], input=data, capture_output=True, check=False)

def tree(rev):
    entries = {}
    for line in git("ls-tree", "-r", "-z", rev).stdout.split(b"\0"):
        if line:
            meta, path = line.split(b"\t", 1)
            mode, _, blob = meta.decode().split()
            entries[path.decode()] = (mode, blob)
    return entries

def blob(sha):
    return git("cat-file", "blob", sha).stdout

def write(path, mode, sha):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    if os.path.islink(path) or os.path.exists(path):
        os.remove(path)
    if mode == "120000":
        os.symlink(blob(sha).decode(), path)
        return
    with open(path, "wb") as handle:
        handle.write(blob(sha))
    os.chmod(path, 0o755 if mode == "100755" else 0o644)

def local_sha(path):
    if os.path.islink(path):
        return git("hash-object", "--stdin", data=os.readlink(path).encode()).stdout.decode().strip()
    return git("hash-object", path).stdout.decode().strip() if os.path.isfile(path) else None

def option(name):
    return next((arg.split("=", 1)[1] for arg in sys.argv if arg.startswith(f"--{name}=")), None)

def stale(path, cutoff):
    return cutoff is not None and os.path.lexists(path) and os.lstat(path).st_mtime < cutoff

def bundle(review, number, path, b, t):
    folder = os.path.join(review, f"{number:04d}")
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, "path.txt"), "w", encoding="utf-8") as handle:
        handle.write(path)
    sides = {"base": blob(b[1]) if b else b"", "remote": blob(t[1]) if t else b""}
    if os.path.isfile(path) and not os.path.islink(path):
        with open(path, "rb") as handle:
            sides["local"] = handle.read()
    for name, content in sides.items():
        with open(os.path.join(folder, name), "wb") as handle:
            handle.write(content)
    if "local" in sides and b and t:
        merged = git("merge-file", "-p", "--diff3", "-L", "local", "-L", "base", "-L", "remote", os.path.join(folder, "local"), os.path.join(folder, "base"), os.path.join(folder, "remote"))
        with open(os.path.join(folder, "merge-diff3"), "wb") as handle:
            handle.write(merged.stdout)

def main():
    remote, report_path, apply = sys.argv[1], sys.argv[2], "--apply" in sys.argv
    cutoff, review = (float(option("stale-before")) if option("stale-before") else None), option("review")
    base, theirs = tree("HEAD"), tree(remote)
    changed_remote = sorted(p for p in set(base) | set(theirs) if base.get(p) != theirs.get(p))
    report = {"remote": remote, "applied": [], "deleted": [], "merged": [], "identical": [], "staleTakenRemote": [], "conflicts": [], "keptLocalRemoteDeleted": [], "keptLocalDeletion": [], "skipped": []}
    for path in changed_remote:
        b, t = base.get(path), theirs.get(path)
        mine = local_sha(path)
        if t and t[0] == "160000" or b and b[0] == "160000":
            report["skipped"].append(path)
        elif mine == (t[1] if t else None):
            report["identical"].append(path)
        elif mine == (b[1] if b else None):
            if t:
                apply and write(path, t[0], t[1])
                report["applied"].append(path)
            else:
                apply and os.path.lexists(path) and os.remove(path)
                report["deleted"].append(path)
        elif stale(path, cutoff):
            if apply:
                write(path, t[0], t[1]) if t else os.remove(path)
            report["staleTakenRemote"].append(path)
        elif t is None:
            report["keptLocalRemoteDeleted"].append(path)
        elif mine is None:
            report["keptLocalDeletion"].append(path)
        elif b is None or t[0] == "120000" or os.path.islink(path):
            report["conflicts"].append(path)
        else:
            with tempfile.NamedTemporaryFile(delete=False) as base_file, tempfile.NamedTemporaryFile(delete=False) as their_file:
                base_file.write(blob(b[1]))
                their_file.write(blob(t[1]))
            merged = git("merge-file", "-p", path, base_file.name, their_file.name)
            os.remove(base_file.name)
            os.remove(their_file.name)
            if merged.returncode == 0:
                if apply:
                    with open(path, "wb") as handle:
                        handle.write(merged.stdout)
                report["merged"].append(path)
            else:
                report["conflicts"].append(path)
    if apply:
        for path in report["deleted"]:
            directory = os.path.dirname(path)
            while directory and os.path.isdir(directory) and not os.listdir(directory):
                os.rmdir(directory)
                directory = os.path.dirname(directory)
    if review:
        pending = report["conflicts"] + report["keptLocalRemoteDeleted"] + report["keptLocalDeletion"]
        report["review"] = {f"{number:04d}": path for number, path in enumerate(pending)}
        for number, path in enumerate(pending):
            bundle(review, number, path, base.get(path), theirs.get(path))
    with open(report_path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, ensure_ascii=False, indent=1)
    print({key: len(value) for key, value in report.items() if isinstance(value, (list, dict))})

main()
