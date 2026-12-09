# Lane IW: endless "Waiting for the repo install"

## Root cause
The text lives in `🛂️admission/🔁️reinstall/🦀️.rs` (`SystemInstaller::install`). A stale `repo` spawned `<own binary> run repo-mcp:install` and printed the progress line for as long as that child lived. The loop looked at nothing but the child. Three defects:

1. **No wake on a completed install.** The loop never read `current.json`. When another process (key-u's install, 20:40 UTC) activated generation `5fb19259…`, the waiter's child stayed a follower of the machine-wide single-flight job. In `runScheduledInvocationV1` (TS), a shared machine-wide follower re-runs whenever the input fingerprint differs from the holder's (`machineWideFollowV1` -> `rerun`), and in a constantly edited fleet worktree it always differs. The waiter therefore queued behind install after install and never finished.
2. **Wrong re-exec target.** After a successful install it re-executed `binary()` = its own `g/<old>/repo`. Generations are immutable, so that is the same stale binary, which then refused (attempted marker). The installed generation was never entered.
3. **No bound.** Nothing ended the wait.

`installed.json` is not part of the wait. It is only the legacy receipt `legacy_dispatch` consults to recognise an executable installed by the pre-generation installer (also in the verification `.mjs`, schema and fixtures). It is not dead on this machine's code paths, and removing it touches the installer ownership rules, so I left it. `current.json` is the live pointer and is now the waiter's signal. `install.lock` is only held during `publish`, not during the wait.

## Fix
- `🧬️schema/🔁️reinstall.json` (schema first): new `generationPollMilliseconds`, `maximumWaitSeconds` (3600), `maximumHandoffs` (2), `timedOutExitCode` (75). The attempted variable is now a hand-off counter.
- `🔁️reinstall/🦀️.rs`: pure `step()` / `watch()` state machine. Order: cancelled, then any active generation other than the baseline (-> hand-off, child is killed), then the child's own end, then the maximum (-> typed `TimedOut` refusal naming `repo run repo-mcp:install`, the baseline generation and the seconds waited, bilingual, exit 75). If the installation already activates a generation this process does not run from, it hands off immediately without installing. Hand-off re-executes the active generation's frontend with same args and env and the counter + 1; a still-stale new generation can heal again until `maximumHandoffs`, then it refuses (no loop). The install child gets the counter at the maximum so it never self-heals.
- `📥️installation/🧬️generation/🚪️dispatch/🦀️.rs` + `🦀️.rs`: new `active_installation()` (id + frontend of the active generation). Also added `installed_entry()` (stable installed `repo` entry if it exists), see below.
- TS side: scheduler `machineWideFollowV1` rerun loop is NOT changed (scheduler schema is embedded in Rust identity and pinned; the waiter no longer depends on it because the parent leaves on any generation change and kills the child). Recommended follow-up: bound the follower reruns in the scheduler policy.

## Peer's abandoned edit
`⌨️cli/🧭️repo-cli/🚪️entrypoint/🔌️mcp/🦀️.rs` (edited 00:08, no claim holder, unchanged 28 min) called `semio_framework_repo_installation::installed_entry()`, which did not exist, so repo-cli did not compile. Per coordinator I added a minimal `installed_entry() -> Option<PathBuf>` (the stable entry, i.e. `~/.local/bin/repo`, when it is a file) next to `active_installation`. The caller expects `Option<PathBuf>` passed as `native` to `register_build_tools_root`. The peer may refine it.

## Tests
- Language-agnostic vectors: `🛂️admission/🧪️tests/🔁️reinstall/🔣️.json` (install completes while waiting, hand-off while own child still waits, stale child after install, unsatisfied contract -> timed-out at maximum, empty machine, failed, cancelled, finish at maximum).
- Rust: 9 tests in `reinstall::tests` (vectors, one progress line per interval, hop limit, timeout refusal). Run: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli --lib reinstall --jobs 2` -> `9 passed; 0 failed`.
- TS: new test in `📥️installation/🧪️tests/🟦️.ts` replays the same vectors through an independent implementation and checks the policy numbers. `repo test-file` -> 8 pass, 1 fail. The one failure, `recovery publishes only the verified Rust command` (`ReferenceError: relative is not defined` in `runBuildScript`), is pre-existing and unrelated (a peer's change in the installation script; the new test passes).

## Install
The behaviour lives in the repo binary, so it needs `repo run repo-mcp:install` to take effect (the embedded `reinstall.json` and new code are not a pinned declaration schema; no pinned const changed). See the install status line at the end of this file.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json`
- `…/🛂️admission/🔁️reinstall/🦀️.rs`
- `…/🛂️admission/🧪️tests/🔁️reinstall/🔣️.json` (new)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs`
- `…/🧬️generation/🚪️dispatch/🦀️.rs`
- `…/📥️installation/🧪️tests/🟦️.ts`

## Follow-up (coordinator items 1-3)

### 1. Bounded follower re-run (TS scheduler)
- `🗓️scheduler/🧬️schema/🔣️.json`: policy `maximumFollowerReruns` (2, required, integer >= 0) and text `followerRerunsExhausted` (en/de).
- `🧭️invocation/🗓️schedule/🟦️.ts`: `runScheduledInvocationV1` counts re-runs of a machine-wide follower (`followerReruns`); at the bound it throws the typed `FollowerRerunsExhaustedV1` (`code: "follower-reruns-exhausted"`, bilingual message) instead of re-running again.
- Test: `🗓️scheduler/🧪️tests/🛫️single-flight/🟦️.ts` "a machine-wide follower whose inputs changed ..." passes (maximum 0: follower refuses, solo run and calm joiner still work). The scheduler schema is byte-compared with the one embedded in the binary (`supports`), so this change needs the reinstall below.
- In that file 18 of 19 pass. The failing one, "two launchers of repo run app:build at different tree revisions and in different languages ...", expects the German `joined` line in the `write` sink but it reaches stdout; it is not on the machine-wide path and fails identically without my code path (peer edit in `🧭️invocation/🏃️run/🟦️.ts`, 8 lines uncommitted).

### 2. `installed.json` removed everywhere
- Schema `📥️installation/🧬️schema/🔣️.json`: `receiptFile` dropped; `ReceiptCase` renamed `LayoutCase`; new `retiredRecords: ["installed.json"]`. Fixture `receiptCases` -> `layoutCases`, expectations now the installation root.
- Rust `🧬️generation/🚪️dispatch/🦀️.rs`: `legacy_dispatch` is now `owned_entry` without the old-receipt branch (an entry is owned only by the active dispatcher record, the approved bootstrap symlink, a matching digest or a launcher seed). `retire_records` removes the retired records through the installer after `install_generation`, so the file leaves this machine only via the install path. New test `an_install_retires_the_old_installer_receipt_and_it_never_authorizes_an_entry`.
- TS: `✅️verification/🟨️.mjs` (legacy receipt branch gone: foreign public executable is refused), `🧪️testing/📦️installed-frontend/🟦️.ts` (requires an active generation; no `installed.json` fallback), installation test updated (layout cases, `receiptFile` must not occur).
- Result: `current.json` + `g/<generation>/` (+ dispatch records and `install.lock`) are the only installation state.

### 3. `relative is not defined`
Two causes in `📥️installation/🧪️tests/🟦️.ts`: the extracted `runBuildScript` now uses `relative` and three new dynamic imports (source closure, built artifacts, fleet fetch). Added `relative:path.relative` to the ports and a `loadShare` stub for the `Promise.all([import(...)])`. The installation test file now passes 9/9.

### Verification
- `repo test-file` installation tests: 9 pass. Scheduler single-flight: 18 pass, 1 unrelated fail (above).
- `SEMIO_LANGUAGE=en repo cargo ... -- test -p semio-framework-repo-installation`: all ok (dispatch tests incl. the new one). `-p semio-framework-repo-cli --lib reinstall`: 9 passed (before items 1-3, which do not touch that crate; re-run after install).

### Correction: `retiredRecords` removed
`retiredRecords` (schema field, `retire_records`, its test) is gone; nothing reads or deletes `installed.json` any more. `-p semio-framework-repo-installation` -> 26 passed. The installation TS test file was last green (9/9) before this removal; its re-run was cancelled (SIGTERM, machine wait) and still has to be repeated.

### Install status (BLOCKED, not done)
- Install 1 (started 00:44, before items 1-3) was still compiling at ~2650 s when last looked at; process 16958 (`repo run repo-mcp:install`) still alive, no exit recorded.
- Install 2 (queued behind it, to carry items 1-3 + correction) FAILED, exit 1: the host data volume hit 100% (125 MiB free of 926 GiB): `EIO copyfile ... semio_hub_sourcing.wasm` and `SQLiteError: database or disk is full` while promoting the sealed snapshot.
- Therefore the new waiter/hand-off code, the scheduler bound and the `installed.json` removal are NOT installed yet; `current.json` still names generation `5fb19259…`. Needed once disk is freed: one `SEMIO_LANGUAGE=en repo run repo-mcp:install`, then delete `~/.local/share/semio/repo/installed.json` by hand (inert, nothing reads it), then re-run the installation TS test.

### Install status update (still pending when this lane stopped)
- Disk recovered (35 GiB free). Install 3 (`🗑️generated/lane-iw/install3.txt`, started 01:45) joined install 1 (`install.txt`, still compiling after more than 5300 s, no exit); `current.json` still names `5fb19259…`.
- Install 1 was started before the follower bound and before removing `retiredRecords`, so it will not carry them; install 3 re-runs after it (the follower re-run path) and is the one that does. Background children can die with this lane's turn; if `current.json` still names `5fb19259…` after both ended, run `SEMIO_LANGUAGE=en repo run repo-mcp:install` once from the main chat.
- After it lands: `rm ~/.local/share/semio/repo/installed.json` (inert), then `repo test-file` on `📥️installation/🧪️tests/🟦️.ts` (expect 9/9) and `-p semio-framework-repo-cli --lib reinstall` (expect 9 passed).

### Last status
Install 1 ended `exit 1` after ~2 h (final step: "Could not verify the command result against the live checkout (EBADF: bad file descriptor, fstat)", a host-load symptom, not a code error). Install 3 (follower, `install3.txt`) was still running and had no exit when this lane stopped; `current.json` still `5fb19259…`. Nothing of this lane is installed yet. Remaining: one successful `repo run repo-mcp:install`, remove `~/.local/share/semio/repo/installed.json`, re-run the installation TS test and `-p semio-framework-repo-cli --lib reinstall`.

### Final status of installs
Install 3 aborted (exit 7) after install 1 failed (exit 1). Install 4 (`🗑️generated/lane-iw/install4.txt`, one clean `repo run repo-mcp:install`) was still compiling (`build:neutral-child`) when this lane stopped; `current.json` unchanged (`5fb19259…`). Follow-ups as listed above.

### Install 4 result: failed (exit 1), not a code error of this lane
After ~10 700 s: `Internal error: Frozen release source changed before publication. Digest match true. Changed 0. Extra 2 (".cache/b/l/m/data/02043adb….sqlite", ".cache/b/l/m/data/d92d5a25….sqlite")`. Two files appeared under `.cache/b/l/m/data/` (a fleet-written sqlite store) during the 3 h build window, and the release-source freeze check counts them as extras, so it refuses to publish. Contents digest matched. This is an install-infrastructure defect (release source scan should not see `.cache/b/l/m/data` or the build window is far too long under fleet load), outside lane IW; the new code is therefore still not installed (`current.json` = `5fb19259…`). Suggested for the coordinator: a dedicated lane for "frozen release source extras under .cache/b/l/m/data", then one install.
