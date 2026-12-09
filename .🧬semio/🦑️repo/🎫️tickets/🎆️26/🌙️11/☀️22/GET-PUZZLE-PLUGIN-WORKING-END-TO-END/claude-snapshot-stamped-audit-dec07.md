# Snapshot-stamped audit, 2026-12-07

## Findings
- No coordinator rule covers this: the only `PROTOCOL.md` (`WORKERS-READY-WITH-LOW-RESOURCES`, 2026-11-14) is the worker-readiness round protocol and says nothing about shared build code. The cause is in ticket scripts, so no shared code was touched.
- The message comes from `require_source_identity` in `puzzle_source_witness.py`. It compares the live tree after the build against digests captured before the build (`capture_source_identity`). Cargo itself compiles from the live tree, so the audit says nothing about what was compiled.
- The audited set was wider than the compiled set: every `*.rs` under 15 source trees, whether or not Cargo compiled it, plus the compiled closure from the Cargo depfile. Edits to uncompiled files caused refusals.
- `verify-current-*.py` call the same function again later with a stamp or receipt, so any later live edit also invalidated a finished artifact.

## Change (done)
- `require_source_identity` with a depfile now judges only the compiled closure: the files in the post-build depfile, the explicit inputs, the toolchain, cargo config, lockfile and manifests, plus all `Cargo.toml` and `*.wit` files under the trees. Uncompiled `*.rs` edits no longer refuse. `source_identity(..., compiled_only=True)` implements it.
- Still refused: a changed digest of any compiled source, lockfile, manifest or input, and any compiled source with no recorded digest (new file in the closure).
- Files: `puzzle_source_witness.py` (edited), `test-puzzle-source-witness.py` and `puzzle-source-witness-cases.json` (new, data-driven cases).
- Test: `repo capacity run --memory=512 -- python3 test-puzzle-source-witness.py` passes 6 of 6 cases (unchanged, uncompiled edit passes, compiled edit, lockfile edit, crate manifest edit and unrecorded compiled file all refused). No Puzzle build was started, and the lane `.d` files are absent, so real depfile formats were not exercised.

## Not solved by the narrowing alone: edits to compiled files during the 2 h build (now solved below)
Edits to files Cargo actually compiled (including `Cargo.lock`) still refuse. Without compiling from a copy, nobody can know which version rustc read. An mtime shortcut (accept a change newer than the artifact) is unsound: a file edited twice hides the first edit.

## Plan for the full fix (owner: whoever owns the Puzzle build lane scripts, this ticket)
1. At build start, copy the closure (previous depfile plus manifests, lock, wit, toolchain) with `cp -p` into a snapshot workspace outside the live tree, with the same relative layout.
2. Run Cargo with the snapshot as the workspace root. Cargo hashes path sources relative to the workspace root, so the warmed target dir should stay valid. This must be measured with one cheap `check` first, since it is unproven.
3. Stamp the digests of the snapshot, taken before and after the build. Refuse only when those differ. Live edits become inputs of the next build.
4. Move capture and compare into one shared function used by both check and verify scripts, which then verify receipt against artifact digest instead of the live tree.

## Snapshot build (implemented 2026-12-08)

### Design
- `puzzle_source_snapshot.py` `materialize(root, base, extras)` reads every source file once, stores the bytes as a read-only blob `base/cas/<sha256[:2]>/<sha256>`, and hard-links it into `base/tree/<same relative path>`. The digest is taken from the bytes that were stored, so there is no gap between hashing and use. A peer editing the live file replaces the live inode only; the blob and the tree link never change.
- File set: git tracked and untracked files plus ignored generated sources below `🌎️hub`, `🧰️framework` and `✏️s` (excluding `node_modules`, `__pycache__`, `target`, `🗑️generated`, `.git`), plus `rust-toolchain.toml`, `.cargo/config.toml`, root `Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json` and the profile scripts. About 176,700 files, 2.2 GB in blobs. A re-sync relinks only changed files and removes files that are gone.
- The tree location is stable per lane (`🗑️generated/snapshot-wasip2/tree`, `🗑️generated/snapshot-browser/tree`), so Cargo sees the same absolute paths on every build of that lane.
- `check-current-wasip2.py` and `check-current-browser-core.py` materialize first, then run the profile script, the Cargo cwd, the toolchain pin, capture and audit all against the snapshot tree. The audit (`require_source_identity`, closure-only as above) now compares the snapshot's compiled inputs before and after the build, so it still refuses if anything inside the snapshot differs from the recorded digests. Live edits are simply the next build's input.
- `verify-current-wasip2.py` and `verify-current-browser-core.py` audit the stamp against the lane's snapshot tree, not the live tree.
- A retained depfile from a pre-snapshot build points at live paths; `capture_source_identity` now also falls back on `ValueError` (outside the snapshot root), so the first snapshot build refreshes the closure.

### Validation (cheap `cargo check`, `repo capacity run --memory=1500`, 3000 MB never admitted within an hour on this saturated host)
Probe: `snapshot-cache-probe.py <package> [live|snapshot|live-again|snapshot-again ...]`, one shared `CARGO_TARGET_DIR`, native host target, dev profile.
- `semio-plugin-actor-input-wire` (about 340 units): live run 165 to 340 units compiled (peers' constant edits invalidate even a warm live target); the snapshot run right after recompiled 189 units, which is a cache miss. The fingerprints show two `path` hash values per crate, one per source location: Cargo hashes the absolute path of path dependencies that sit outside the invoked workspace (here every framework crate), so a snapshot at another path does not reuse the live target.
- Snapshot after live: not reused. Snapshot after snapshot at the same path: reused. `semio-os-store-space-schema` from the snapshot: 1 unit compiled (the crate that had failed earlier), then `snapshot-again` compiled 0 units in 9.9 s.
- Findings that shaped the file set: the snapshot needed root `Cargo.toml` (workspace inheritance), ignored generated `🤖️generated/*.rs` files, and root `package.json` plus `📋️project.json` (the `MutationLeaf` derive finds its workspace root by that pair; without them it failed with "descriptor owner does not exactly match source owner").
- Cold materialize on this loaded host: 345 s, 213 s, 150 s, 121 s, 135 s (2.2 GB read and hashed each time). Small next to a 2 h build.

### Does the warmed cache survive?
- The existing live lanes (`builder/lane-wasip2/t`, `current-wasm/t`) are NOT reused by the first snapshot build: the absolute path is part of the unit identity, so that first build is a full cold build (about 2 to 2.5 h, same as a cold rebuild today).
- Every later build of the same lane reuses its own snapshot target, and Cargo (with `checksum-freshness`) rebuilds only crates whose snapshot content changed. A rebuild after unrelated peer edits therefore no longer recompiles everything the live tree churned, which is what made warm live builds recompile 165 or more units.
- Option not taken: a bind mount of the snapshot over the repo path (not cross-platform).

### Tests
`python3 test-puzzle-source-witness.py`: 12 of 12 cases pass (6 audit cases, plus snapshot digests the files, tree files are read-only hard links, live edit after snapshot does not reach the tree, tampering with a snapshot file is refused, a re-sync picks up live edits and drops deleted files). The data is in `puzzle-source-witness-cases.json`. No full Puzzle build was run.

### Files
New: `puzzle_source_snapshot.py`, `snapshot-cache-probe.py`. Changed: `puzzle_source_witness.py`, `check-current-wasip2.py`, `check-current-browser-core.py`, `verify-current-wasip2.py`, `verify-current-browser-core.py`, `test-puzzle-source-witness.py`, `puzzle-source-witness-cases.json`. The probe's generated tree was deleted.

## Dec 8: first real snapshot build

The snapshot WASIp2 build linked the Puzzle component at 07:33 (attempt r2, 847 crates). It compiled entirely from `🗑️generated/snapshot-wasip2/tree`.

The post-build audit still refused it, wrongly, with "9285 audited source paths changed". The cause was the first link in a fresh lane:
- No retained depfile existed at capture time, so `capture_source_identity` fell back to the fixed watched trees.
- The new closure also contains paths outside those trees, such as the procedural plugin. They had no recorded digest, so they counted as changed.

Fix (test first, 3 new cases in `puzzle-source-witness-cases.json`, 15/15 pass):
- `require_source_identity` takes an optional `baseline`: the digests `materialize` took before the build.
- A closure path missing from the capture is checked against that baseline.
- `check-current-wasip2.py` and `check-current-browser-core.py` pass their snapshot digests.

Independent proof for the 07:33 component: `audit-snapshot-closure.py` checks that every Cargo closure path is still a hard link to the blob named by its own SHA-256. Result: **11382 closure sources, 0 mismatched**. Live-tree edits during the build could not reach this component.

## Dec 8: snapshot location and toolchain

- **Location:** snapshots now live at `.cache/s/<lane>` (`snapshot_base`; `p2` for WASIp2, `pb` for browser).
  - Under `🗑️generated` in the ticket, the mirrored sources exceeded the 256-character path contract, and `repo tools exec` refused them.
  - The deepest live path is 210 characters. The snapshot prefix adds 17, so the longest snapshot path is 227.
- **Toolchain:** a snapshot lane must call the pinned toolchain's Cargo directly, not `repo tools exec cargo`.
  - Started inside the snapshot, `repo` treats the snapshot as its checkout and loads its TypeScript kernel sources from there.
  - Its source reader refuses multi-link files ("Bounded physical Source revision required"), and every snapshot file is a hard link to a content-addressed blob.
  - A `repo`-owned snapshot build, recommended earlier, must therefore resolve its own sources from the live checkout, or from copies with a single link.

## Dec 8: whole-tree snapshots are too inode-expensive

- **Cost:** one whole-tree browser snapshot costs about 298k inodes, 148k of them directories, because the emoji taxonomy is very deep. On this host (5.97M inodes, shared by every session and the fleet installs) that pushed `/home` below the soft inode watermark (238k free). `repo` then answers "Waiting for host recovery" and admits no new work for anyone.
- **Decision:**
  - The browser snapshot build was stopped at about 12:20 and the snapshot deleted.
  - The browser side stays verified by the Dec 7 19:50 build (all close-stall layers).
  - The only Puzzle change since then is the derive-only `Ord` fix.
  - Today's tree is proven by the WASIp2 snapshot build, 20/20.
- **Long-term fix:**
  - Snapshot only the Cargo input closure, not the whole tree: every workspace `Cargo.toml`, `Cargo.lock`, the toolchain and config files, plus the sources in the lane's last depfile and its build-script depfiles, reconciled after the build from the new depfile.
  - That is tens of thousands of files instead of 230k.
  - This belongs in `repo` (one stable path per lane), with `repo`'s own source reader resolving against the live checkout.
