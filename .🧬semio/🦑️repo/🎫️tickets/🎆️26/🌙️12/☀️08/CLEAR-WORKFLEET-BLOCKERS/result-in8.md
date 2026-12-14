# Lane IN8: install flight 57 prep (12/12 03:44-05:40) - NOT FLOWN

## Done
- Read brief, result-in7/bts/exc/flw/stl, INSTALL REQUEST lines (BTS, EXC, FLW, FMD, VCS, LNF, DLK note). Waited for BTS's own cargo test (pid 87232) instead of duplicating it; it ended 03:53 (no result line posted by BTS for it).
- Loose-object test (coordinator question): `semio-framework-replica-engine a_loose_object_with_other_bytes_...` run alone (04:00-04:40, 29 min compile): FAILS at the first assertion, local bytes "local bytes of the same object" stay, i.e. the file is KEPT/held back, not dropped. Cause is NOT BTS probation, OLD older-copy or NEW fences: the probation/retired drop in `fold` returns early when no retirement record of the origin exists (none in the test); the test and its TS twin `🧪️tests/🪨️loose-equal.ts` are NEW and untracked (git: `??`, test absent from HEAD), and neither the Rust `follow::put` nor TS `materialise` has any loose-object replace branch yet (put goes merge_local -> hold_back -> keep_local for a differing local file). It is an unimplemented feature of an in-flight lane (test-first), not a regression; flight is not affected. Fix (not done, owner unknown): in `follow::put` and TS materialise, when `loose_object_id(path)` is Some and the local file differs, skip merge/hold_back and install the inbound bytes without ledger/kept events.
- engine lib compiled (test build finished), so the engine crate has no compile errors with BTS/OLD/NEW edits.

## Not done / blockers
- Step 0 check of boundary/native/daemon/repo-cli/tiers: my first check used the wrong package name (`semio-shared-worktree-boundary`; real name `semio-framework-replica-boundary`) and exited 101 immediately, so nothing was verified by it. The corrected `repo cargo test -p semio-framework-replica-boundary` (for `git_shared`/`the_path_policy_vectors_hold`) waited 57 min: capacity queue, then "Blocking waiting for file lock on artifact directory" held by peers' workspace-wide `cargo check --keep-going` runs (pids 23817, 33521 ...). I killed my own queued run (pid 51336) at 05:40.
- Step 1 `SEMIO_REPO_SEAL=promote repo tools list` ran 04:45: exit 1, "promotion lock of an entry was not obtained ... another promotion holds it" (peer promotions in flight); must be repeated right before the flight.
- LNF repo-cli `session::place` compile check and typecheck of its 5 TS files, DLK (waiting for PBR), flight, native record + bootstrap entry check, g1-server v25 check, `bun nat-publish-code.ts --pin`: NOT done.
- No worker armed/un-retired; no store change.

## Recommendation
Flight needs the shared cargo artifact lock for ~35+ min plus the pre-checks; peers' long `check --workspace` runs block it. Ask peers to stop workspace-wide checks, wait for PBR's coordination line, then run: check -p semio-framework-replica-boundary,-replica-native,-replica-tiers,-replica-daemon,-repo-cli (plus lanes/image-shards for LNF), promote seal, `repo run repo-mcp:install`.
