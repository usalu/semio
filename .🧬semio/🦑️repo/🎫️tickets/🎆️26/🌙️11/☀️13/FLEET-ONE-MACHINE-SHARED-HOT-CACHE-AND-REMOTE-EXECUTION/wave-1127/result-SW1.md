ready to land: SW1 (11 files, queued, precheck prints OK): a test sandbox is reclaimed only when its owner process is gone; the age of a live owner no longer matters.

Stage: /Users/ueli/semio-wave-sp/1205/SW1 (no stacking needed, no shared files with SL1).

## Owner of /private/tmp/st501 and the cause
- `/private/tmp/st501` is the short host-wide sandbox parent `st<uid>` of `🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox` (layout in `📐️layout`, `testSandboxParentV1`; used when TMPDIR is too long). Below it: `<agent-session>/<8-hex sandbox>/{artifacts,tmp,images,cache,owner.json}`, `ports/`, `reclaim.stamp`.
- Sweeper: `reclaimAbandonedTestSandboxesV1` (`♻️reclaim`), run by every `createTestSandboxV1` (at most every 5 min, host-wide, any agent's session) and, per session, by `reclaimAgentSessionSandboxesV1` (agent-session collection). The Rust twin `♻️reclaim/🦀️.rs` has the same rule.
- Defect: `abandonedTestSandboxV1` was `!alive(pid) || heartbeatAge > staleHeartbeat (1 h)`. The owner heartbeat is the mtime of `owner.json`, refreshed by an unref'd 30 s `setInterval` of the creating process. A live owner whose timer does not run (sync-blocked or starved runner, host load 45-110, owner row mtime preserved by clones or copies) was declared abandoned and its whole tree (tmp, timeline.jsonl, reads.json) removed under the running test: ENOENT. The shared fixture even asserted "live pid, heartbeat 3600001 ms -> abandoned". Secondary: liveness was pid-only (a reused pid keeps a dead sandbox forever, and "unknown" from the process probe counted as dead).
- No other sweeper touches `st501`: image-sweep and the disk guard only cover private-repo roots (`sg`, `r…`) and use the owner row of `.owner`; `reclaim.stamp` is this module's throttle.

## Fix (owning module, schema-first, cross-platform)
- `owner.json` and port lease rows record the owner identity: `pid` + `startMs` from `ownProcessIdentityV1()` (the repo identity helper, as in SL1).
- `testProcessAliveV1(pid, startMs?)`: pid absent -> gone; with `startMs` the existing `processHolderAliveV1` (reused pid = gone); an unreadable process table never frees.
- `abandonedTestSandboxV1(facts{pid,startMs,directoryAge})`: abandoned iff the owner is gone. A row with no readable owner is reclaimed only after the existing 60 s grace (covers the instant between mkdir and owner write). No age-of-live-owner rule remains.
- Removed: heartbeat timer, `heartbeat` option, `heartbeatMilliseconds`, `staleHeartbeatMilliseconds` (protocol, schema, Rust, fixture, the one `heartbeat:false` caller in the invocation test harness).
- Rust twin: same rule (`abandoned(pid, directory_age, alive)`); it has no start-time reader, so pid-only there (only keeps more, never frees a live owner).
- Port-lease sweep uses the same owner predicate.

## Files (11)
sandbox/{`🔣️.json`, `🧬️schema/🔣️.json`, `📐️layout`, `📁️root`, `♻️reclaim/🟦️.ts`, `♻️reclaim/🦀️.rs`, `🔌️ports`, `🧪️tests/🟦️.ts`, `🧪️tests/🦀️.rs`, `🧪️tests/🧫️fixtures/♻️reclaim.json`} and `testing/📥️invocation/🧪️tests/🧫️harness/🟦️.ts`.

## Proof (proof-slot, direct bun, own mini overlay, nice 15, transpiler cache off, pinned python)
- New language-agnostic vectors (`♻️reclaim.json`, shared by TS and Rust): dead owner abandoned at any age; live owner kept at 0, 3600001 ms and 2^53-1 ms; ownerless row only past 60 s.
- New TS test "old sandbox of a running owner survives every reclaim ...": a real child process (independent oracle: the real process table) owns a sandbox whose files, owner row and directories are 30 days old; both reclaim entry points, also with `now` +1 year, keep it and its file; after SIGKILL of the child the next reclaim removes it. New test: owner row and port lease carry `pid`+`startMs` equal to `ownProcessIdentityV1()`. Updated test: a live-pid sandbox 7 days old is now kept, a live pid with a wrong start time (`startMs:1`, reused pid) is removed.
- RED on live code: 3 fail (the old-live-owner test reproduces the deletion exactly: live child's 30-day-old sandbox reclaimed; identity row missing; vectors). GREEN with the stage: whole sandbox test file 25 pass, 0 fail (435 expects).
- Rust: standalone mini crate with the staged `♻️reclaim/🦀️.rs` and `🧪️tests/🦀️.rs` plus the shared fixture, nightly-2026-07-20, offline: 2 pass (vector test, dead-releases/live-keeps-home test, now with a live owner kept at +4e9 ms).
- tsc (strict, bundler resolution) on the staged tests + harness closure: no error in sandbox, identity or harness files.
- Not run: `repo stage chain`, agent-sessions/doctor suites (they pass `alive:(pid)=>boolean`, still type-compatible), Windows (the identity helper is the cross-platform one SL1 uses).
- Precheck: SW1 OK, queue line `SW1 /Users/ueli/semio-wave-sp/1205/SW1` at the end.

## Notes for other lanes
- Sandboxes already on disk have owner rows without `startMs`: judged by pid alone (processHolderAliveV1 with startMs 0 path), nothing breaks; no migration.
- Pre-existing, not fixed here: a sandbox is also disposed by `afterAll` of the file that created it (`atTestEnd`), so a module-level cached `testScratchRootV1()` shared across files of one bun process can still see its dir vanish after the first file ends. If an ENOENT recurs after SW1 lands with the owner alive, look there (not at the sweeper).
- Scratch in `T/🗑️generated/SW1/` (mkov.ts, run.sh, rust.sh, rust-proof): delete when done.
