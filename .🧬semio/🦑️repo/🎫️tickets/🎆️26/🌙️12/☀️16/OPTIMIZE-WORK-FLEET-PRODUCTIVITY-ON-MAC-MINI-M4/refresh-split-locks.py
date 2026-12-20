"""🔐️ Lists per-artifact Cargo.lock files that hold a split parent crate but lack its new child crate, and (with `refresh`) refreshes them path-only and offline (`cargo update --workspace --offline`, the `lock` operation of the cargo manager), restoring any lock whose registry/git entries would change. Usage: refresh-split-locks.py list|refresh [all] (`all` also takes locks that hold a split parent and fail `cargo metadata --locked --offline` for another path-only reason). Prints TSV `status<TAB>dir<TAB>detail`."""
import os, re, subprocess, sys
root = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
P = "semio-framework-"
splits = {P+"job-context-step": [P+"job-context-ledger"], P+"io-sqlite-snapshot": [P+"io-sqlite-snapshot-physical"],
          P+"replica-engine": [P+"replica-engine-"+s for s in "authority retire modules history drift ring compare refresh".split()],
          P+"value-native-decoding": [P+"value-native-decoding-loan", P+"value-native-decoding-continuation"],
          "semio-ui-contract-values": ["semio-ui-contract-values-"+s for s in "compare copy original".split()],
          P+"repo-tool-spawn-policy": [P+"repo-tool-spawn-policy-raw"],
          P+"repo-cli": [P+"repo-cli-"+s for s in "build-request serve-command fleet-command resident-client mesh-ensure test-rust-command tool-declarations session-command leases-command cache-status-command graph-reset".split()]}
env = {**os.environ, "RUSTC": "rustc", "CARGO_BUILD_RUSTC": "rustc", "RUSTC_WRAPPER": "", "CARGO_BUILD_RUSTC_WRAPPER": "", "CARGO_NET_OFFLINE": "true", "CARGO_TARGET_DIR": "/Users/ueli/.cache/semio/fleet-opt-check"}
def names(t): return set(re.findall(r'^name = "([^"]*)"', t, re.M))
def ext(t):
    return sorted((m.group(1), m.group(2)) for m in re.finditer(r'name = "[^"]*"\nversion = "[^"]*"\nsource = "([^"]*)"(?:\nchecksum = "([^"]*)")?', t))
def cargo(d, *a): return subprocess.run(["cargo", *a, "--offline", "--manifest-path", f"{root}/{d}/Cargo.toml"], env=env, capture_output=True, text=True)
refresh = sys.argv[1:2] == ["refresh"]
everything = sys.argv[1:] == ["refresh", "all"]
for lock in subprocess.check_output(["git", "ls-files"], cwd=root, text=True).split("\n"):
    if not (lock == "Cargo.lock" or lock.endswith("/Cargo.lock")) or "tickets" in lock: continue
    path = f"{root}/{lock}"; d = os.path.dirname(lock) or "."; text = open(path, encoding="utf8").read(); n = names(text)
    miss = sorted(c for p, cs in splits.items() if p in n for c in cs if c not in n)
    if not miss and not (everything and n & set(splits) and cargo(d, "metadata", "--locked", "--format-version", "1").returncode): continue
    miss = miss or ["(stale for another path reason)"]
    if not os.path.exists(f"{root}/{d}/Cargo.toml"): print("nomanifest", d, "", sep="\t"); continue
    if not refresh: print("stale", d, ",".join(miss), sep="\t"); continue
    if cargo(d, "metadata", "--locked", "--format-version", "1").returncode == 0: print("current", d, "manifest does not need the new crates", sep="\t"); continue
    r = cargo(d, "update", "--workspace")
    after = open(path, encoding="utf8").read()
    if r.returncode != 0 or ext(text) != ext(after):
        open(path, "w", encoding="utf8").write(text)
        print("restored", d, (r.stderr.strip().split("\n") or [""])[-1][:160] if r.returncode else "registry/git entry changed", sep="\t"); continue
    ok = cargo(d, "metadata", "--locked", "--format-version", "1").returncode == 0
    print("refreshed" if ok else "refreshed-still-stale", d, "", sep="\t")
    sys.stdout.flush()
