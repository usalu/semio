# Land Rust Gate: Over-Cap Fleet Fan-Out (2026-12-07)

## Result
A scope above `gate.maximumCrates` (400) is no longer NOT VERIFIED by default. `rustGateV1` plans the groups, fans them out over idle fleet workers through the same `RustFleetPortV1` the in-cap path uses, merges per group, and refuses only when the groups exceed what the fleet takes in a bounded number of rounds. Promoted with `SEMIO_REPO_SEAL=promote repo` (sealed snapshot d7bf7233be45).

## Design
- **Policy (schema-first)**: `gate.fanout = {workers: 75, rounds: 4}` in `rust-change/🔣️.json`; new `Fanout` definition in `rust-change/🧬️schema/🔣️.json` (`validateRustDocumentV1("Fanout", ...)`). Group size stays `gate.groupCrates` (24), workspace grouping stays `rustPlanV1`. Maximum = `workers x rounds` groups (300 groups, about 7200 crates).
- **Planner** (`rust-change/🌬️fanout/🟦️.ts`, new): `rustFanoutV1({crates, groups})` returns `inline` (<= cap, `gate.parallel`), `fanout` (above cap, groups <= workers x rounds, parallel = workers) or `refused`. Decided on the real plan, so workspace fragmentation counts.
- **Scope**: `rustScopeV1` no longer judges the cap (removed the `unverified` crate-count string); the gate decides after planning.
- **Fan-out**: `rustGateV1` runs touched groups first, then dependents, in a pool of `fan.parallel` over the unchanged fleet port. Touched failure still stops dependents.
- **Merge**: gate passes only if every group passes. Result lines add a summary (groups, on fleet, native, failing) and one line per failing group with its worker and failing crates (en/de).
- **Progress and cancellation**: `fanout.plan` notice up front, `fanout.progress` (done of total, failures so far) after each group; the abort signal is checked before every group, queued native groups included.
- **Refusal**: groups > workers x rounds returns `unverified`, reason `too-large` (land semantics unchanged), nothing run, bilingual actionable `fanout.refused` text (split the change, `repo affected --dependents`, or raise `gate.fanout`).
- **Fallback**: a group the fleet declines runs natively via `rustLocalSerialV1`, strictly one at a time, with a `fanout.native` notice and the summary line counting native groups.

## Files
- Changed: `rust-change/🔣️.json`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json` (7 `fanout.*` keys), `🟦️.ts` (scope, validator type), `🚦️gate/🟦️.ts` (gate, `rustLinesV1` takes optional fanout).
- New: `rust-change/🌬️fanout/🟦️.ts`; tests `rust-change/🧪️tests/🌬️fanout/{🔣️.json,🐍️.py,🟦️.ts}`.
- Updated tests: `🧪️tests/🟦️.ts` (manifest-closure scope test no longer expects unverified), `🧪️tests/🔒️lock/🟦️.ts` (too-large refusal test sets `fanout` and `groupCrates` small).

## Tests
- Python oracle (`🐍️.py`): partitioning (workspace slices, touched apart), cap, fan-out and refusal boundaries (399/400 over cap, 300 vs 301 groups, workspace fragmentation, the window-refactor shape of 4,558 dependents) against the TS planner, plus schema validation.
- Integration over a fake fleet with real on-disk crates: peak concurrency under the worker bound, progress notices, per-group failure lines in en and de, native serial fallback (peak 1) with the notice, in-cap unchanged, refusal runs nothing (en/de), cancellation stops dispatch.
- Results: new fanout 5/5; rust-change 24/24; families 4/4; land 3/3; held-native 1/1; task-view fallback 4/4; verdict-reuse 8/8; lock 6/7, manifest 2/3.
- The two remaining failures call real cargo, which fails on an unrelated uncommitted edit of `.cargo/config.toml` (`unstable.embed-metadata` expected true/false, found a string). Not touched by this change.

## Caveats
- A hand-run cargo on 190 native groups can take hours if the whole fleet is unavailable; the output says so per group but the gate does not shorten it.
- Mid-task I mistakenly wrote the new test file over `rust-change/🟦️.ts` (a failed `cd` in a shell chain); restored it from `git show HEAD:` (read-only) and re-applied the edits, diff against HEAD is the 4 intended lines. The concurrent-edit window was seconds.
- Live fleet was not exercised, only the fake port.

## Follow-up: why gate groups got "queue-timeout: connect" (VDI 3805)

**Cause (found by reading both channels, not by a live probe).** The endpoint, session, credentials and worker registration are shared: gate groups and compile units both go through `openOffloadSessionV1` and `executeOffloadV1`, so nothing is wrong there. The difference is placement semantics:
- Units submit with `semio-offload=queue` (`offloadPlatformV1`: queue when `queue` or a pin is set) and wait `queueMilliseconds` = `offloadQueueWaitMillisecondsV1` (120 s default, adaptive to the scheduler's measured p90, up to 300 s; 1 h when pinned).
- The checkout-test channel the gate used (`offloadCheckoutTestV1`) always submitted `if-idle` and left the queue window at the 8 s default, with the 3 s connect window ahead of it. Under `if-idle` a busy scheduler (load 15, 3 to 7 ready workers, memory pressure, as `repo fleet status` shows now) either declines at once or does not answer within the connect window, and `queue-timeout` falls straight back local. A gate group is long (up to 1500 s budget) and not latency sensitive, so declining instead of queueing is the wrong policy for it. (Note: the fleet currently shows 3 ready workers, not 75 idle; the fan-out sizes for the declared 75 and degrades to native when workers are missing.)

**Fix.** The gate now uses the unit channel's queue semantics:
- `offloadCheckoutTestV1` takes `queue` and `queueMilliseconds`; with `queue` the platform carries `semio-offload=queue` (`checkoutTestPlatformV1(..., queue)`) and the execute call gets `queueMilliseconds` plus the same amount added to the execute budget and deadline (default `offloadQueueWaitMillisecondsV1`, so it follows the policy and the scheduler's measured wait).
- `rustFleetPortV1` sets `queue:true`. Test-file offload keeps `if-idle` (unchanged).

**Tests** (`checkout-test/🧪️tests/⏳️queued-gate/🟦️.ts`, 2 pass): queued vs unqueued platform value, `queueMilliseconds`, and execute budget and deadline differing by exactly the policy wait; the Rust fleet port passes `queue:true` to the offload. Existing checkout-test suites (46, 3, 8, 1) and rust-change (24, fanout 5) pass. Promoted.

**Not verified live.** I did not submit a gate group to the real fleet. The next VDI 3805 `repo land check` will show whether groups now report `QUEUED` and a worker; if they still time out in `connect` (the 3 s window for the first scheduler row), the scheduler itself is not answering `Execute`, and that is a fleet-side load problem rather than the gate's channel.

## Follow-up: six rounds and merged native fallback

**Lane-pool crash (fixed first, promoted).** `landAwaitOverlaySlotV1` read the queue folder with `readdirSync`; a concurrent run's cleanup (my own `rmdir` of an empty folder) or a fresh host made it ENOENT. The folder is now created on demand (`draw`) and drawn again, with the ticket, whenever the read finds it missing. Test: folder absent at the start, and removed three times during a wait; the waiter still gets the freed slot (slots suite 8/8).

**1. Bound.** `gate.fanout.rounds` is 6, so the maximum is `workers x rounds` = 75 x 6 = 450 groups (about 10,800 crates); the bound was already derived from the declared fleet size times rounds, nothing fixed. The `Fanout` schema definition now carries a bilingual note on why (a root rename reaches about 4.5k crates, 377 groups of 24). Fixtures: the window-frame-alias shape (1 touched, 4000 + 209 workspace-fragmented dependents) is 377 groups and fans out at 6 rounds but is refused at 4; 450 groups fan out, 451 are refused (the oracle takes a per-case policy override).

**2. Merged native fallback (`rust-change/🌬️fanout`).** Groups the fleet declines no longer run one cargo each:
- `rustNativeBatcherV1` collects declined groups, waits `gate.fanout.native.coalesceMilliseconds` (2000) for company, then merges all pending groups of one Cargo workspace (and family and phase) into one `repo cargo check -p a -p b ...`; chunks are packed by group up to `rustNativeBoundV1` = free memory (capped by `gate.memory.capMegabytes`) over `native.crateMegabytes` (4), never below one group (6144 MB gives 1536 crates per run). Runs go one at a time; groups arriving during a run form the next run.
- Attribution stays per crate: the gate parses a run once, each group takes the errors of its own crates and the crates that built; the lead group of a run also carries errors of crates outside every group (a failing dependency) and a whole-run fault (cargo failed without naming a crate, reported once, not per group). The summary and per-group lines (`group N (local): ...`) are unchanged.
- Progress: `fanout.batch` notice per run (groups, crates, workspace) plus the existing per-group and `fanout.progress` lines. Cancellation: an aborted group is dropped from a waiting or queued run and a fully aborted run does not start; the signal still reaches cargo.
- `rustLocalSerialV1` is removed (the batcher is serial by construction).
- Batch size is limited by how many groups wait at once, which is the pool width (`workers`, 75 groups of 24 is up to 1800 crates), so 377 groups become about five shared builds, not 377 cargos.

**Tests** (`🧪️tests/🌬️fanout`, 6 pass): planner and the new window-frame-alias, six-round boundary cases against the Python oracle; native bound and run partitioning (one workspace, workspaces and families apart, memory chunks, floor of one group, cap on free memory) against the oracle; batcher behaviour (one cargo at a time, every group gets its run, cancellation of waiting and queued groups); fake-fleet integration with no worker: 6 groups become one run of 29 crates, d03 and d17 attributed to their own groups (`group 2`, `group 5`), clean runs pass, a nameless cargo fault fails once, in-cap scope unchanged. rust-change 24, families 4, land 3, queued-gate 2 pass; the lock suite's one failure is the real-cargo `.cargo/config.toml` problem seen before. Promoted.

**Caveat.** Each declined group waits in a fleet queue first (`queue:true`, up to the policy wait) before it can join a native run, so with a nearly empty fleet the first native run starts after that wait; the merged build then replaces hundreds of separate cargos. Live fleet and a real 377-group run were not exercised.

## Follow-up: regression-aware Rust gate

**Problem.** A crate-carve landing was refused for about 18 crates (process, lease, cache, launcher) that also fail on the live tree. The gate only forgave failures the fleet board listed with the same code and file; the board was missing them, and anything it did list was matched too loosely.

**Rule (`rustVerdictV1`, `rustSameErrorV1`).** A failing crate is pre-existing (not attributed) only when the live baseline fails it with the same error code, the same file and the same first message line (cut to `gate.diagnosticCharacters`, one a prefix of the other, so a cut board record still matches) and the stage touches neither the crate nor the directory of the failing file. Everything else is a regression and blocks, so there is no new waiver: a crate whose error the stage changes (different code, file or message) stays a regression, and a touched crate always blocks even if it also fails on the live tree.

**Baseline status (cheap, two sources).**
1. The broken board the gate already reads (`rustKnownBrokenV1`) answers first, now with the stricter comparison.
2. For the remaining failing, untouched crates, `rustBaselineV1` (new port `ports.baseline`, wired into `landRustV1`) checks only those crates on the live tree: `root` itself as the overlay through the warm door, merged per Cargo workspace and family into shared native runs of at most the memory-derived bound, one at a time, cancellable. The errors cargo names are the baseline; a run that names nothing leaves the failures regressions (safe default). Notices: `baseline.start` (how many crates are checked) and `baseline.done` (how many fail the same way). It runs only if something is left open, never for touched crates, never when nothing failed.

**Report (en/de).** The result lists "Regressions (blocking): N" first and "Pre-existing failures (not attributed to this change): N" second, each capped at `gate.listedFailures` with a "more" line; the pre-existing row text now says live tree or fleet board. Verdict documents are unchanged (the `preexisting` flag already existed in the schema).

**Tests** (`🧪️tests/🧬️baseline`, 4 pass):
- Python oracle fixtures: pre-existing failure, new regression, failure changed by the stage (different message, code, and file), touched crate failing the same on the baseline, error inside a touched directory, 18 pre-existing plus 1 regression, a cut board message still matching.
- Fake-fleet integration: both lists in en and de with regressions first, baseline asked with exactly the failing crates, board answers before the baseline, touched crates and clean runs never ask, an empty baseline leaves regressions, cancellation propagates.
- Default baseline: only failing crates, merged per workspace and family, `overlay` and `root` are the live tree, errors read from cargo output.
- rust-change 24, fanout 6, families 4, land 3 pass; the lock suite's one failure is the unrelated real-cargo `.cargo/config.toml` problem. Promoted.

**Caveats.** The baseline needs a native cargo run on the live tree (the fleet ships only the changeset delta), so it costs about one warm shared build per workspace when failures exist; with a live tree that is itself mid-edit by peers, a crate that compiles there but not in the stage correctly stays a regression. Not exercised against a real 18-crate case.
