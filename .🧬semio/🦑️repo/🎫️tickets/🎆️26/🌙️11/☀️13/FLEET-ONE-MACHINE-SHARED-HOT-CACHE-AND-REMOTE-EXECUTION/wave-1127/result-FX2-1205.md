ready to land: FX2a (/Users/ueli/semio-wave-sp/1204/FX2/a/stage, 2 files, no after) and JH2c (/Users/ueli/semio-wave-sp/1204/FX2/b/stage, 2 files, after JH2a,JH2b); precheck OK for both. JH2 gaps (real custody-loss gate test, reservation ticket in the job beat) NOT done.

(Named result-FX2-1205.md because `result-FX2.md` already holds the 12/04 FX2 lane; it was left untouched.)

# FX2 (12/05): pack-json, mcp and cli Rust tests with JH2

## 1. semio-framework-pack-json
- Not broken on live any more: `cargo check -p semio-framework-pack-json` (pinned nightly-2026-07-20, private target, clone of live at 01:45) finishes clean, 2 warnings (unused qualification in `📥️decode/🧳️receiving`).
- Cause of JH2's error: a peer split the crate (new `semio-framework-pack-json-core`, files written 00:14-00:15) and added the `semio-framework-pack-json-core` dependency to the facade `Cargo.toml` only at 01:06. In between, `pub use semio_framework_pack_json_core::*` was unresolved. Cargo.lock already carries the edge. No stage needed, none queued.

## 2. mcp and cli with JH1 + JH2a + JH2b on live
Stages applied with a 3-way merge (`git merge-file`: stage tree, recorded base, live), no conflicts.
- Baseline live mcp: 37 pass, 1 fail (`deadline_cancels_running_child`, 10 s wall under load 50).
- Found and staged:
  1. FX2a (live, not JH2): a landed peer change (01:51) added `stage lock` and `stage cargo` rows to the operations catalogue without exposing or excluding them, so every `BuildSurface::embedded()` test failed ("catalogue rows neither exposed nor excluded: stage lock, stage cargo"). FX2a exposes `stage_lock` (maintain, `--json` bound, one `stage` positional, en/de), excludes `stage cargo` (reason: minutes-long free cargo line, run it as a job), and adds the tool plus three vectors (valid, no stage, switch in stage position) to the shared fixture. Verified alone on live: mcp 38 pass, 0 fail.
  2. JH2c (JH2a bug): `job attach` and `job cancel` had no `flags`, so they inherited the operation flags (`--json --agent --key`); `--agent` collided with the identity input ("tool job_attach has duplicate input agent") and the tools would have exposed `--key`/`--json` without meaning. Both now declare `"flags": []`. JH1 gap: native `BUILD_VERBS` lists `job` (catalogue) but the shared entrypoint fixture did not; added `job` and one vector. With JH2c: mcp 38 pass, 0 fail.
- cli with JH1+JH2a+JH2b+JH2c: lib 101 pass, 0 fail (needs `SEMIO_TEST_ARTIFACT_DIR`). The integration test `test-file-verdict` needs `MODULE.bazel` at the root, absent in the clone: not run. Scheduler snapshot/store/command and capacity status Rust edits compile and their tests pass.
- TS side not re-run: it reads the same asset and fixtures (the TS entrypoint test loads the same `buildVerbs`, so it should now see `job`).

## 3. JH2 gaps
- Not done: a gate test that really loses ledger custody, and the reservation ticket in the job beat. Both need the TS overlay with JH1, D1, MM1b, N3c, MM1c-a2, MM1d2 stacked; JH2 reported that overlay as inconsistent, and rebuilding it was out of reach at load 50 after the Rust proofs.

## Notes
- A file copied from live keeps its old mtime; cargo without checksum freshness then misses the change (the switch from JH state back to live state passed only after `touch`).
- Overlay (APFS clone of the framework and some roots), private target dir and logs are deleted.
