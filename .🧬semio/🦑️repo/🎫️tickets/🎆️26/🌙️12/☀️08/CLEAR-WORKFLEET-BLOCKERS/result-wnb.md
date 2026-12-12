# Lane WNB result (12/12): the fleet receives the native binary per platform, by itself

## Design (schema first)
- Schema `🔄️native/🧬️schema/🔣️.json`: `Publication` (policy), `Record`, `Upgrade` (rule text), `UpgradeCase`; fixture rows `upgrade` (12) in `🔄️native/🧪️tests/🧫️fixtures/🔣️.json`; Python oracle `🧪️tests/🐍️.py` plays them (agrees).
- Store layout: `<store>/v1/native/<target>/<publishedAtMs>-<sha16>/{native.json, repo[.exe]}`; content addressed, complete by one directory rename, newest 4 kept, max age 7 days. Record: target, sha256, bytes, sourceDigest (native sources digest, nullable), generation, publishedAtMs, publisher.
- Rule: newest record of the target wins; installed is current if same sha256 or same source digest; otherwise baseline = publication time of the record naming the installed sha256, else mtime of the installed file (a hand-copied newer binary is never downgraded); stage only a record newer than the baseline.

## Done
1. Publish (install): `publishNativeAfterInstallV1` in `💻️client/🔌️mcp/📥️installation/🟦️.ts`, called by `InstallScript.run` after the stage step; self-checks the binary first (a failing one is never published), reads the source digest from the self-check record, publishes to the fleet store of this machine. Non-fleet machine: nothing, says so.
2. Worker staging, both twins, on the 300 s timer:
   - TS: `upgradeNative` in `🔁️replica/🟦️.ts` (heartbeat `upgradeTimer`, after 120 s uptime, boot-entry machines only) -> `upgradeNativeFromStoreV1` -> exit 75 after staging so the boot starts the native engine. The boot gate also tries the store publication when `native/repo` is missing.
   - Rust: `semio_framework_replica_native::{records,publish,upgrade,upgrade_from_store}` (`🔄️native/📤️publication/🦀️.rs`) driven by `Supervision::tick` (new duty, texts `supervise.native.staged/failed` en+de); the existing exe watch restarts the daemon after the stage (fresh file + rename; macOS no in-place overwrite). Payload size+sha256 checked against its record, self-check must pass, its reported source digest must equal the record's.
3. Source digest in the binary: `🔄️native/📦️packages/🦀️rust/build.rs` embeds `SEMIO_NATIVE_SOURCE_DIGEST` (env given, else `native_digest` of the tree below the package when PROFILE=release, i.e. the frozen cut of an install; live-tree dev builds embed none so edits never recompile it). `native::embedded_digest()`; `replica self-check` reports it in `SelfCheck.digest` (schema field existed, was always null). `stageNativeV1`/`native::stage` write that into `native/repo.digest` (else record digest, else sha256), so the attester's `running` equals the worktree's native digest when the cut matches and the spurious `pending` ends.
   Boot program v23 -> v24 (`.d.mts` updated); `stageNativeV1` gains `expect`, results carry `sourceDigest`.

## Verified by running
- Rust `repo cargo ... test -p semio-framework-replica-native`: 10/10 (5 new: fixture rows, publish/prune, malformed skip, stage + source digest, tampered/foreign refused).
- Rust `... test -p semio-framework-replica-daemon --lib supervise`: 11/11 incl. new timer test (published binary staged by a ticking daemon, repo.digest written).
- `repo test-file` entry tests: 38/38 (3 new: policy == schema + fixture rows, publish/list/prune, upgrade/stage/refuse tampered/foreign).
- Python oracle agrees.

## Not done / caveats
- Not run: install step end-to-end, the TS `upgradeNative` inside a live daemon, `repo typecheck` of the touched TS, full daemon/lib test suites, a Windows run. `repo cargo --configuration=release -- check -p semio-framework-replica-native` exit 0 (release build script ran the tree digest); the embedded VALUE was not read back from a built binary.
- A platform is served only after some machine of that platform has installed (or otherwise published) once; Windows workers receive nothing until a Windows machine publishes (no cross-build).
- build.rs digest is of the tree below the package; an install's frozen cut is assumed to hold the full tree (if it does not, the digest differs from the worktree's and the attester just reports pending as before). Fleet unit cache of build-script outputs was not examined; `SEMIO_NATIVE_SOURCE_DIGEST` in the environment overrides it.
- Existing g1-server entry keeps repo.digest = sha until its next stage.

INSTALL REQUEST (WNB): native daemon + repo binary (replica-native, daemon supervise/selfcheck), TS replica daemon (`🔁️replica/🟦️.ts`), boot program v24 (`🥾️entry/🟨️.mjs`), install script (`📥️installation/🟦️.ts`). Needs `SEMIO_REPO_SEAL=promote repo tools list` before flying. The first install after this publishes the binary; workers pick it up within about 5 min after they run boot v24 code.
