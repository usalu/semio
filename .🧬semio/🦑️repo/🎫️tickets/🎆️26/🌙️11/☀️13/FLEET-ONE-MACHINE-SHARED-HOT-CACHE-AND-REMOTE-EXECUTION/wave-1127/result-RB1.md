ready to land: RB1a (18 files, after FX4a,PY1a) then RB1b (4 files, after RB1a); then run once: `repo run repo-mcp:install`

# RB1: the installed native `repo` is a managed tool-setup row

## What it does
- Row `repo-native` (group `all`, runtime role group): pin = digest of the Rust sources the command is built from (`pin.format: "source"`, producer `repo-native`). Digest = every file `mod`/`#[path]`/`include!` reach in each crate of the Cargo path closure of the `repo` CLI crate, the closure manifests (workspace `members`/`exclude` dropped), the `Cargo.lock` entries the closure reaches, `rust-toolchain.toml`, `.cargo/config.toml`. A new unrelated crate or lock entry elsewhere in the monorepo moves nothing.
- Verification reports a typed `differs`/`missing` (en/de) naming installed and expected digest and "install it with: repo run repo-mcp:install": `nativeAbsent`, `nativeUnrecorded` (installed by a path that recorded no digest), `nativeReplaced` (another generation is active), `nativeStale`.
- Atomic install reuses the existing generation store (not a new `<tools>/repo/<digest>` path, which would break custody verification): versioned `g/<generation>/`, signed where required, switched by one `rename::publish`; the old generation keeps its inode. Retirement (`retireRepoNativeGenerationsV1`) removes a generation only if not active, not the replaced one, not named by a dispatch record, older than 1 h, and no process maps its executables (`lsof` on macOS, `/proc` on Linux, Windows refuses deleting a running exe; unknown keeps).
- One publication point: `InstallScript` (RB1b) records `source.json` (digest + generation) only if the sources did not change during the publication, otherwise removes it, then retires. Every installer path ends there: `repo run repo-mcp:install`, native bootstrap `.sh` line 1373, `.ps1` line 895, the bootstrap-cli `install` port, the setup provisioner.

## Proof
- Red on this machine (read-only): installed `~/.local/bin/repo` is a legacy plain file, `repo-native` reports `differs`, `nativeUnrecorded`, found `-`, pin `12b9c528...`; source digest takes 5.1 s cold here, 1.7 s warm.
- Green: new law test (19 + 3 tests) in `🦑️repo-native/🧪️tests`: verdict vectors vs independent Python (`🐍️.py`); setup red to ok with a fake provisioner; source digest vs Python (tomllib) with the file set from real `rustc --emit=dep-info` on a fixture workspace, moving exactly with reached files / closure manifests / locked crates in closure / toolchain and not with unrelated crates, workspace members or unrelated lock entries; record and reading in a private HOME; retirement vs Python incl. a real running process (kept `mapped`, retired after kill; found and fixed an `lsof` exit-1 misread); one-rename keeps the held inode; macOS `codesign --verify`.
- Rust law `replacing_the_active_generation_leaves_the_previous_executable_to_its_own_inode_and_handle` passes (private target dir, pinned nightly, empty wrapper) with the two neighbouring generation tests.
- Overlay runs: 86 pass 0 fail (repo-native, installation, land inputs, tool-setup table, role-scope, disk-preflight, command, links). Stage-restricted tsc: no error in touched files (only pre-existing ones elsewhere).
- Precheck: RB1a OK, RB1b OK. Another queued stage (FX5a: conflict on its own plan/failure paths) shows a conflict not touching RB1 files.

## Deviations and risks
- No end-to-end run of the real installer (needs a full native build, as FX4 for its watcher); the provisioner is `repo run repo-mcp:install` as a child and was proven only against a fake provisioner and the unit laws.
- `repo-native` is in the runtime role group: every worker's `repo tools setup all` rebuilds the native command when its sources change. The step-progress stall bound may cut a silent long cargo build.
- Not changed (RB1c dropped): the shell `ln -sfn` launcher links in provision `.sh` (lines 797/802/805) and bootstrap `link_user_tool`. They are symlink swaps for launcher/tools, never in-place overwrites of the native binary (no SIGKILL risk). A non-atomic window remains, left out of scope.
- Python on PATH here lacks `tomllib`; tests use the pinned interpreter via `testPythonV1`.

## After landing, once
`repo run repo-mcp:install` (turns the legacy file into a generation, records the digest; afterwards `repo tools verify repo-native` is `ok`, and any later source change reads `differs` until `repo tools setup repo-native`).
