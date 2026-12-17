"""One-time explicit lock operation: refresh every stale tracked Cargo.lock with an online `cargo metadata` and keep it only when no registry/git package entry changed; otherwise restore the backup. Writes TSV rows `status<TAB>dir<TAB>detail` to stdout."""
import os, re, shutil, subprocess, sys, hashlib
root = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
backup = sys.argv[1]
env = {**os.environ, "RUSTC_WRAPPER": "", "CARGO_BUILD_RUSTC_WRAPPER": "", "RUSTC": "rustc", "CARGO_TARGET_DIR": "/tmp/lock-refresh-target"}
env.pop("CARGO_HOME", None)
def entries(text):
    out = []
    for block in text.split("[[package]]")[1:]:
        f = dict(re.findall(r'^(name|version|source|checksum) = "([^"]*)"', block, re.M))
        if f.get("source", "").startswith(("registry+", "git+")): out.append((f["name"], f.get("version", ""), f["source"], f.get("checksum", "")))
    return sorted(out)
def meta(d, *flags):
    return subprocess.run(["cargo", "metadata", *flags, "--format-version", "1", "--manifest-path", d + "/Cargo.toml"], cwd=root, env=env, capture_output=True, text=True)
locks = [l for l in subprocess.check_output(["git", "ls-files"], cwd=root, text=True).split("\n") if (l == "Cargo.lock" or l.endswith("/Cargo.lock")) and "tickets" not in l]
for lock in locks:
    d = os.path.dirname(lock) or "."
    if not os.path.exists(f"{root}/{d}/Cargo.toml"): print("nomanifest", d, "", sep="\t"); continue
    if meta(d, "--locked", "--offline").returncode == 0: print("current", d, "", sep="\t"); continue
    path = f"{root}/{lock}"; saved = f"{backup}/{hashlib.sha1(lock.encode()).hexdigest()}.lock"
    before = open(path, encoding="utf8").read(); open(saved, "w", encoding="utf8").write(before)
    run = meta(d)
    if run.returncode != 0:
        if open(path, encoding="utf8").read() != before: shutil.copyfile(saved, path)
        print("broken", d, next((l for l in run.stderr.split("\n") if l.startswith("error")), "")[:200], sep="\t"); continue
    after = open(path, encoding="utf8").read()
    if after == before: print("unchanged", d, "", sep="\t"); continue
    if entries(before) != entries(after): shutil.copyfile(saved, path); print("restored", d, "registry/git entry changed", sep="\t"); continue
    print("refreshed", d, "", sep="\t")
    sys.stdout.flush()
