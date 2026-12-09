# Result key-u: g1-m08 refused g1-server with bad-signature

## What failed
`repo fleet collect g1-m08` from g1-server (request `1560991fd131`, 14:47) was refused with `bad-signature`; the refusal is written as a permanent result, so the request is never retried.

## Cause (evidence and inference)
- The store holds a single, consistent registration for g1-server (`origins/g1-server/fleet-auth.json`, sequence 1, 2026-11-23; the same file m02 and m11 verify against). Re-verifying the real request `1560991fd131`, and three others from g1-server, with a fresh `createFleetRegistryV1` against `/Users/Shared/semio-store` returns **true**. So the signature is valid and the registered key is current; there is no key rotation, no host-name keying (the registry is keyed by origin id) and no wrong lookup.
- So m08's long-lived worker verified against a stale or empty view. `realFleetCollectSigningV1` keeps one registry for the whole process (`registry??=`). `verifyFleetDocumentV1` refreshed at most once per 5 s TTL and then refused outright if the cached key did not match. `refresh` is bounded by a 1.5 s timeout and swallowed errors, and marked the view as freshly checked even when the read failed or timed out. On a machine with disk and memory pressure (m08) a timed-out or lagging read leaves the old or empty view in place for a whole TTL. A registration that the replica caught up on, or rotated, since the last read was therefore refused.
- `learn()` for an unknown origin is rate-limited to once per second and also swallows timeouts. An origin whose registration could not be read looks `pending`, and that was reported as a forged signature and refused for good.
- I cannot observe m08's in-process view after the fact, so the exact trigger (timed-out read versus replica lag) is inferred. Both are fixed by the same change.

## Fix
- `verifyFleetDocumentV1` (identity `🟦️.ts`): if the signature does not verify against the cached view, force one re-read of the store (`refresh(true)`) and check again, at most once per second per registry. A superseded key stays refused and a forged signature stays refused.
- `createFleetRegistryV1.refresh`: a failed or timed-out read no longer counts as fresh; it is retried after about one second instead of after a whole TTL.
- `FleetCollectSigningV1.verify` now returns `boolean|undefined`. The real signing returns `undefined` when verification fails and the store has no usable registration for the origin yet (`pending`). The worker pickup then leaves the request for the next pickup instead of writing a permanent `bad-signature` refusal. A requester the store never registers is ignored until the request expires (15 min), not refused.
- Docstrings updated.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts`
- `.../🌐️remote-cache/🛰️fleet/🪪️identity/🧪️tests/🟦️.ts` (new test: key registered after the last read of a long-lived registry verifies after the forced re-read; old key and forged signature stay refused)
- `.../🧺️fleet-collect/🟦️.ts` (tri-state verify, pickup leaves undecided requests)
- `.../🧺️fleet-collect/🔌️real/🟦️.ts`
- `.../🧺️fleet-collect/🧪️tests/🟦️.ts` (new test: undecidable requester leaves the request for the next pickup, which then runs it)

## Verification
- `repo test-file` identity tests: passed, 10 pass, 0 fail.
- `repo test-file` fleet-collect tests: passed (36 tests by direct `bun test`, same result; repo run exit 0).
- `repo fleet collect g1-m08 --what=unit-cache --dry-run` run from this machine: requested, picked up, running, would free 0 B in 4 s, exit 0 (request a4587a4a60bb). Caveat: it ran from this machine, not g1-server, and m08's worker was still on the old code, so it shows m08 accepts a valid signature, not that the fix is live there.
- Unverified: m08 and g1-server must restart their workers and pick up the replicated code before the fix takes effect. The Rust `🦀️.rs` identity sibling was not touched or checked (`repo cargo` is broken); it has no `verifyFleetDocumentV1` counterpart that I found.
- Note: the failed request asked for class `implementation`, not `unit-cache`.

## Follow-up 1: Rust sibling
- `🌐️remote-cache/🛰️fleet/🪪️identity/🦀️.rs` (crate `semio-framework-repo-fleet-identity`) is a client only: signer, primitives and `registration::read_origin_key`. It has no registry, no document verification and no fleet-collect worker, so there is nothing to mirror (no TTL cache, no deferral). `read_origin_key` already reads the store on every call and returns `None` on any failed read, which gives the TS semantics by construction: re-read each time, no stale view, no slow retry. The other Rust hits (`fleet-status` judge, `shared-worktree` attest) only read `fleet-auth.json` and were not changed.
- Added test `a_registration_is_read_from_the_store_every_time_never_from_a_cached_view` in `.../🪪️identity/🧪️tests/🦀️.rs`: missing file, torn write, then valid write is seen at once; a replaced (tampered) registration is never answered from an earlier read.
- `repo cargo ... check --tests -p semio-framework-repo-fleet-identity`: exit 0 (one pre-existing style warning at test line 84, not mine).
- `repo cargo ... test -p semio-framework-repo-fleet-identity`: 9 passed, 0 failed.

## Follow-up 2: `repo fleet collect g1-m08 --what=implementation` (request e74ae86f799b)
- m08 accepted the request: requested, running, no `bad-signature`. (Run from this machine, not g1-server; the old m08 worker code was still live.)
- The collection itself failed on m08: `implementation failed ... promotion ended with 1` while promoting the live tree to a sealed snapshot, 0 B freed, after 199 s, exit 1. That is a separate fault in the implementation collector (snapshot promotion on m08), not a signature problem. Not investigated further; log in `.cache/f/runs/20261208T141807279Z-18760-9ux1ut`.

## Follow-up 3: m08 "promotion ended with 1"
### What the evidence shows
- The collect result `collect-result-e74ae86f799b.json` carried only `promotion ended with 1: ache/🟦️.ts.` plus two `[implementation] Promoting the live tree ...` progress lines. The collector kept `tail.slice(-300)` of the promoter output. The promoter prints one progress line per sealed entry (door and kernels) after any refusal, so the last 300 characters were progress lines and the end of a path. The promoter's own refusal text had been pushed out before it reached the result. That is the reporting defect.
- The refusal reasons that m08 records itself (`origins/g1-m08/refused.json`, 59 rows) show the gate's real failures. 49 of 59 rows are `self-check exited with 0: Self-check passed...` (candidate rejected for another reason, for example a moved pointer). The two newest rows (11:08 and 11:48 today) are `self-check exited with 1: 🔁️replica/🏃️daemon/🛟️supervise/📖️texts/🔣️.json: languages must be a non-empty list of names`. An earlier row is `the daemon does not boot: footprint 516 MB over the budget of 193 MB`, and one is a watchdog kill (transient). So the self-check fails when a replicated file is half-written or a peer edit is in flight, or when the host is memory-starved. The live copy of that texts file is well-formed now (12:48).
- m08's refusal at 14:18 is not in `refused.json` (last write 12:28), so the exact reason for that run is not recoverable from the store; it was lost to the truncation above. At that time m08 reported `level=danger hold=true trigger=swap-ceiling` (swap 24-25 GB used of a 16 GB machine) and stage `repo-mcp` not ready.

### Fix (reporting; root cause of the lost reason)
- `🧺️fleet-collect/🚀️implementation/🟦️.ts`: new `promotionReasonV1(tail)` drops the promoter's progress lines (`[implementation] Promoting/Waiting/Promoted`, `[capacity]`), joins the rest (the refusal, rollback reasons) newest last and bounds it at `implementation.reasonCharacters` (1200); the whole tail when nothing else remains. The failure is now `promotion ended with <code>: <promoter's own refusal>`.
- `🧺️fleet-collect/🧬️schema/🔣️.json`: `implementation.reasonCharacters: 1200`.
- Test: `🧺️fleet-collect/🧪️tests/🚀️implementation/🟦️.ts` ("a failed promotion carries its own refusal, not the per-entry progress lines that follow it"); 4/4 pass by `bun test` and `repo test-file` (passed, 136 s; 4 files changed under it while it ran, as warned).

### Retry
- `repo fleet collect g1-m08 --what=implementation` (request 44771e98e8d1, 14:27): requested, but m08 never picked it up within 600 s (`Stopped waiting after 600 s`, exit 2). The request file is in g1-server's origin dir only; m08 wrote no result. At the same time m08's `memory.json` was 14 min old and in `danger`/`hold`, so its worker is starved or held by swap pressure. This is a host capacity condition on m08 (swap 25 GB, about 2.6 GB available), not a signing or code fault; the fix cannot be observed on m08 until the machine recovers and its worker loads the new collector.

### Not done / open
- The m08 promotion failure itself is not fixed: the likely causes are the self-check failing on an in-flight replicated file or under memory starvation, which the reporting fix will now name when it recurs. A real fix needs m08's memory pressure relieved (swap at 25 GB). I could not verify the gate on m08.

## Follow-up 4: hold gate, m08 swap consumers, relief classes
### 1. Where does the hold gate the pickup?
- Nowhere directly. `hostWardenHoldsV1` (`🛡️warden/🟦️.ts`) is consulted only by the capacity gate (`🎫️gate/🟦️.ts` `heldByWardenV1`) for requests that declare an operation of `holdOperations` (run, cargo, exec, ...) or need at least 512 MB, and by the respawn wait. `createFleetCollectPickupV1.tick` (`🧺️fleet-collect/🟦️.ts`) and the sidecar timers (`🚦️ready/🟦️.ts` line ~1998, `🗄️cache/🟦️.ts`) never read the warden. The relief collectors that spawn nothing (`leaked-processes`, `unit-cache`) are not gated; `cache-images` and `implementation` start `repo cache gc` / `repo fleet status`, small operations outside `holdOperations`, so they are not held either. I therefore did not add a relief-class bypass: there is no hold to bypass, and inventing one would be a dead branch.
- What actually silenced m08: the pickup runs on the timer of the readiness supervisor process. `ready-wedge.json` (14:30): "the readiness supervisor's event loop stood still for 351 s", the launcher SIGTERMs it. Under swap thrash (150-590 MB/s out) the whole process, and with it the pickup, stops. `ready.json` and `memory.json` of m08 have not been written since 14:24 (about 19 min at the time of writing), so there is no live worker to answer.
- One real defect found on the way and fixed: while the role restarts, `busy()` returned "restarting", and `handle` turned it into a permanent `busy` refusal, so a request arriving during a restart was refused for good. A request is now left unanswered for the next process (new optional port `draining`, `🧺️fleet-collect/🟦️.ts`; wired in `🔌️real/🟦️.ts`, `🚦️ready/🟦️.ts`, `🗄️cache/🟦️.ts`, which no longer pass `busy` for the drain). Test: "a request that arrives while the role restarts is left for the next process, never refused for good" in `🧺️fleet-collect/🧪️tests/🟦️.ts`; 37/37 by `bun test` (repo test-file not rerun for this last edit).

### 2. What holds about 25 GB of swap on m08? (`memory.json` 14:23)
- Backing: compressed 7.8 GB + swap 18.9 GB = 26.8 GB; the warden attributes 20.4 GB (76 %) to processes it owns, the rest to foreign ones (985 foreign processes, 42.5 GB footprint, only 2 heavy). RAM 16 GB, 2.6 GB available.
- Managed subjects: 4 `bun-eval` processes with 14.8 GB in total and 8489 CPU-seconds (plus the stage, 66 MB). Known `others`: Claude 4.0 GB (20 processes, not ours), the fleet `boot.sh run` tree 1.5 GB, loginwindow, a bun sidecar tree 0.57 GB, Finder.
- Long-lived processes of ours in the census: the replica supervisor `--boot-child run` (pid 22496, 2 h, 1371 MB resident, 2514 CPU-s), the `dev mcp stdio os` server (pid 1466, 25 h, 440 MB), the sidecar `health` role (pid 212, 8 h, 143 MB, running stale code), the warden (108 MB), and five `ugrep ... --line-buffered` filters left from agent sessions (16-19 h old, 2-3 MB each, harmless).
- I cannot name the 14.8 GB: the census records the kind and total of the subjects but no per-process rows, and the resident sizes in `tree` (about 2.5 GB) do not account for it, so most of it is swapped footprint of the four `bun-eval` loaders. I did not guess a leak source and made no leak fix. The next step needs a per-subject list (pid, owner, footprint) in `memory.json`; that is a closed record also read by the Rust fleet-status reader, so I did not change it blind.

### 3. Retry on m08
- `repo fleet collect g1-m08 --what=leaked-processes --dry-run` (request 81df831b9a05) was requested and not picked up within 100 s: m08's readiness supervisor is wedged or restarting (see above). `implementation` was not retried because `leaked-processes` must come first. Both stay pending until m08's worker runs again; the requests expire after 15 min and have to be reissued then.

## Follow-up 5: per-subject rows, what the bun-eval subjects are, draining test
### 3. `repo test-file` on the draining change
`repo test-file .../🧺️fleet-collect/🧪️tests/🟦️.ts`: passed (exit 0, snapshot sha256:5ffd7e8529d4, 2553 files unchanged on the live tree), including the "request that arrives while the role restarts" test.

### 1. Per-subject rows in `memory.json` (schema first)
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json`: new definition `SubjectRow` (closed: `pid`, `kind`, `elapsedSeconds`, `megabytes` required; `owner` up to 240 characters and `cpuSeconds` optional) and `State.subjects.top` (at most 8 rows). The Mirror (`State` or `Absent`) is the record the worker publishes, so the mirror carries it too.
- TS writer (`🔁️loop/🟦️.ts` `writeState`): the 8 heaviest subjects by footprint (whole process tree), with the owner label and the CPU seconds of the root process (`lastOwned`, the per-process CPU the tick already measured). Type `HostWardenSubjectRowV1` in `🛡️warden/🟦️.ts`.
- Rust readers: `🚢️fleet-status/🛡️memory/🦀️.rs` compiles the very same schema (`include_str!`), so it admits `subjects.top` and rejects an unclosed row without a code change; `memory_of` and `project` keep the closed memory fact (rows are not projected into `fleet status`: that fact is a byte-identical contract of the TS, Python and Rust twins with golden fixtures, which I did not change). New Rust test file `🚢️fleet-status/🛡️memory/🧪️tests/🦀️.rs` (closed row, required footprint, at most 8 rows, projection unchanged), wired in the crate.
- TS test: `🛡️warden/🧪️tests/🟦️.ts` (state of a mounted loop carries 1 to 8 `top` rows sorted by footprint, a row with an extra key is refused by the validator). Warden suite by direct `bun test`: 80 pass, 2 fail: `victim choice: the danger cancel takes the large process...` (an id field mismatch `p203`, in code I did not touch) and the python-jsonschema agreement test, which timed out at 5 s on this loaded host; neither is in a path I changed.
- NOT verified: the Rust test and `check`. `repo cargo` refuses with "the installed repo is older than the checkout's Cargo contract; reinstall it with `repo run repo-mcp:install`". Run `check --tests` and `test -p semio-framework-repo-fleet-worker-memory` once the reinstall is done. The Rust test file is uncompiled.

### 2. What the `bun-eval` subjects are
- Not evaluators. The kind `bun-eval` (`🛡️warden/🧬️schema/🔣️.json`, rank 53, admission 512 MB, no cap) matches any `bun -e/--eval/--print` or `bun .../<64 hex>.loader.js`. The loader is the process of one `repo` command: the sealed implementation starts each `repo ...` invocation as `bun <digest>.loader.js` (`markWardenDoorsV1` calls such a subject a door). So the 4 subjects are four `repo` commands in flight (agent or fleet runs, for example `repo run`, `cargo`, `test-file` waiting for capacity), and `megabytes` is the sum over the subject's whole process tree (`classifyWardenSubjectsV1`: every process whose chain reaches the subject), so 14.8 GB is the footprint of four build trees with their cargo/rustc/bun children, 8,489 CPU-seconds of build work. They are not resident evaluators that stay and grow; each ends with its command.
- Consequently there is nothing to recycle: ending a door "throws away the whole run" (warden doc), so the memory safety law never cancels a door, only its descendants. The existing budget is the admission (512 MB at start) and the capacity gate, which on m08 admitted four concurrent trees on a 16 GB machine because the pressure signal came late (swap at 25 GB). I added no recycling. The new `subjects.top` rows will show the owner and command of each tree on the next census, which is what is needed to tell a legitimate build from a runaway one.

## Follow-up 6: run-slot admission on small hosts, two warden test failures
### 1. Admission (TS and Rust twins, schema first)
- Numbers of m08: 16384 MB total, floor 4096 MB (`floorMinimumMegabytes`), budget 100 %, so 12288 MB above the floor. With `slotMegabytes` 4096 the run slots were 3, and the memory.json grants were booked at only 1920 MB each (3840 MB for 2 grants) while the trees reached about 3.7 GB each (4 trees, 14.8 GB footprint, swap 25 GB). Slots counted grants, never the footprints the grants actually showed.
- Change: `slotMegabytes` of `run`, `run-many`, `affected` 4096 -> 6144 (`🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`): 2 slots on a 16 GB host. And a further slotted run now also waits (`run-slots`) while the footprints of the held slotted grants (observed memory, never less than the reservation) plus the grants already admitted this round plus one slot exceed the 12288 MB room: one tree that grew to 9 GB blocks the second run, two trees of 3.7 GB fill both slots.
- TS: `hostRunRoomMegabytesV1` and the footprint rule in `slotsLimited` (`🌡️host-capacity/📏️decision/🟦️.ts`); schema description of `slotMegabytes` updated (`🧬️schema/🔣️.json`). Rust: the same rule in `📏️decision/🎫️queue/🦀️.rs` (`held_grants`, `admitted`, `held`; `observed`/`reserved` as in the TS twin).
- Tests with m08's numbers: TS `🧪️tests/🎰️run-slots/🟦️.ts` (slots 2 for 16384 MB, no third tree, a 9 GB tree blocks the next run, a 3.7 GB one does not), 5/5 by `repo test-file` and `bun test`; Rust `🧪️tests/🎰️run-slots/🦀️.rs` wired into `🧪️tests/🧿️companion/🦀️.rs` (crate `semio-framework-capacity-decision`). The Python oracle reads `slotMegabytes` from the policy, so its slot counts follow the change.
- NOT verified: both Rust changes (the rule and the test). `repo cargo` still answers "the installed repo is older than the checkout's Cargo contract; reinstall it with `repo run repo-mcp:install`". Open Rust checks to run after the reinstall: `check --tests` and `test -p` for `semio-framework-capacity-decision` (this change) and `semio-framework-repo-fleet-worker-memory` (follow-up 5).

### 2. Warden test failures (now 82/82 by `bun test`)
- `victim choice ... p203`: not nondeterministic, the test was stale. The shared fixture (the oracle of the victim order, the same for the Python and Rust twins) expects the cancel of `p203` (a test binary of 1500 MB, 600 s: the least work lost per megabyte among the processes that free the 519 MB deficit), while the test hard-coded the biggest process `p202`. It now asserts the fixture's expected actions, a test binary (never the small cargo step) and that the victim frees at least the danger deficit.
- python-jsonschema agreement: the test spawns python twice on the whole fixture; the 5 s default wall clock expired on a loaded host. The test now carries its own 120 s timeout (`🛡️warden/🧪️tests/🟦️.ts`).

## Follow-up 7: Rust checks after the reinstall
- `repo cargo ... check --tests -p semio-framework-capacity-decision -p semio-framework-repo-fleet-worker-memory`: **passed** (Finished `dev` profile in 1m 33s, no error). Run `20261208T150934666Z-94612-ewqsfx`; the compiler warnings in that log belong to `semio-framework-value-*` crates, none to the two crates checked (no warning names them). This compiles the run-slot rule, the Rust run-slots test (`🧪️tests/🎰️run-slots/🦀️.rs`) and the fleet worker-memory test (`🛡️memory/🧪️tests/🦀️.rs`).
- `repo cargo ... test -p <both crates>`: **not finished**. The run sat in the capacity queue for more than 40 minutes ("waiting 2560s for cargo: not enough free memory / memory pressure is raised", need 1699 MB, about 1.8-2.0 GB spare) behind other cargo jobs, never admitted, so no test has run yet. The identity crate was not touched again, so I did not recheck it. Rerun when the host has room: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-framework-capacity-decision -p semio-framework-repo-fleet-worker-memory`.

## Follow-up 8: parent-memory refusal of the `repo` bin link (admission)

Diagnosis
- The refusal comes from the native Rust broker of `repo cargo` (`🛰️broker/🦀️.rs`, started by `🛤️session/🦀️.rs`), not from the TS component pass. The 4096 MiB is the cold conservative ceiling of a strict native final link (`predicted.max(unit_ceiling::budget_bytes)` while the unit has no exact history), not a measured peak (authored/measured peak of the repo bin: 1450 MB / 1355 MiB). The grant (2048 MiB, "memory broker budget 2.0 GiB" for 1 job) is `fixed + typical unit`, independent of that ceiling.
- No `[admission]` growth line precedes the refusal, so the broker had no growth port (`growth_of` returned `None`) or the grant was never asked to grow. A strict link has no serial fallback, so the refusal can never be satisfied by retrying; `settleRefusedUnitV1` nevertheless printed "NOT RUN (capacity, retry later)".

Changes (schema first, TS and Rust twins)
- `RefusalV1.retryable` (`const false`) in the admission schema; TS broker sets it for a parent-memory refusal that no growth round produced; Rust `decode_verdict` turns it into a "NOT RETRYABLE" bilingual message naming the needed grant with exit status 78 (not 75), so the settle loop stops.
- Rust native broker (`🛰️broker/🦀️.rs`): `refuse(..., final_refusal)` writes the same `"retryable":false` wire when no growth stage produced the refusal. New test `a_final_link_above_a_grant_that_cannot_grow_is_refused_as_not_retryable` passes.

Verification
- `test -p semio-build-scheduler decodes_terminal`: 1 passed.
- `test -p semio-framework-host-capacity-tests run_slots`: `a_16_gb_host_admits_at_most_what_its_trees_leave_room_for` ok (the companion crate; the coordinator's `-p capacity-decision` run does not include it). Worker-memory: 2 new tests ok.
- `test -p semio-framework-repo-cargo-broker`: 19 passed, 1 failed: `growing::a_grant_that_shrank_is_grown_again_for_the_next_unit` (release after `done` not observed, line 212 of `🧪️tests/🌱️growth/🦀️.rs`). My edit only touches the refusal wire; a peer is concurrently editing the same file (`measured_peaks`, `outlierFactor` in the broker schema). Not proven pre-existing.
- TS: growth test 16/17 and parent test 7/8 (two failures in code I did not touch: "a partly paid native growth ..." and "live parent reservation is authoritative ...").
- `test --jobs 2 -p semio-framework-repo-cli -- only_runtime_tools every_refusal_reason every_preparation_refusal`: NOT green. Build of the `repo` bin still hits the old refusal text (exit 3), because the wrapper executable used by the build is the installed `repo`, which predates this change; a reinstall is needed to see the new wording.

Not done (open design item)
- The sizing fix: the outer grant still does not cover the broker's cold ceiling for a final link. Options: (a) cargo-grant minimum for linking subcommands = fixed + final-link budget (relies on reduced-start + growth), (b) make `growth_of` failure loud and always wire the growth port for `repo cargo`, (c) learned peak hint file written by the broker on refusal and read by sizing. I did not implement one without a way to verify it end to end.

## Follow-up 9: growth port always wired, authored cold peak in Rust, peak hint loop

Why the port was absent
- `growth_of` (`🛤️session/🦀️.rs`) returned `Option` and swallowed three distinct causes: `bound()` finds no valid checkout policy (the host-capacity schema contract of the checkout differs from the one compiled into the binary, which a stale installed `repo` meets whenever a peer edits that schema), no `SEMIO_HOST_CAPACITY_DIRECTORY`, no current executable. Any of them left the broker without growth, and a strict final link then refused with no growth round.
- Now `growth_of` returns `Result<Growth, &'static str>` (`unbound-checkout`, `no-executable`, `no-capacity-directory`); `attach` fails the launch with the bilingual `growthUnavailable` message (schema first in `🛤️native/🧬️schema/🔣️.json`). A launch with a memory grant can no longer run a broker without a growth port.

Cold ceiling from the authored peak
- The TS broker already priced a cold strict final link at `predictPeakBytesV1([authored peak])` (`recordedUnitPeakBytesV1`, headroom 1.15 from the admission policy) before the flat `finalMegabytes` budget; the Rust broker still used the flat 4096 MiB. Both read now one shared lookup: `cargoRecordedPeakMegabytesV1` (TS) / `recorded_peak_megabytes` (Rust) in the cargo-grant module, over `unitPeakClasses`, fixture rows `recordedPeaks` in `🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json` (shared by both twins).
- Rust broker `estimate`: `predicted.max(predict_peak_bytes([authored peak]))`, flat ceiling only when no peak is authored. Test: `a_cold_final_link_of_an_authored_unit_is_priced_by_its_authored_peak_not_the_flat_ceiling` (repo bin: 1450 MB x 1.15, below 2048 MiB).

Peak hint loop (schema first: `Policy.peakHints` in the cargo-grant schema)
- Writer: after a growth round or a refusal both brokers leave `<capacity dir>/cargo-peak-hints/<package>.json` (`{version, megabytes}`, the largest wins): TS `writeCargoPeakHintV1` via the new broker option `hintDirectory` (component pass and artifact pass pass `SEMIO_HOST_CAPACITY_DIRECTORY`), Rust `write_peak_hint` via `Config.hint_directory` (set by the session from the child environment).
- Reader: `cargoPeakHintOfLineageV1` / `read_peak_hint`; `boundCargoRequestV1(request, ceiling, peakHintMegabytes?)` prices each job at least at the hint, so the next grant of an invocation naming the package covers the largest unit it met. Wired in both sizing callers (`🧰️tools/🏃️run` and the host-capacity gate `ask.lineage`). The Rust sizing (`policy.rs`) has no units-hint counterpart today and was not given one.
- Tests: fixture rows `peakHints` run by both the TS test and the Rust `prepared_cargo_child_matches_the_portable_grant_cases`; the TS growth test asserts the refusal leaves the hint; the Rust test `a_final_link_above_a_grant_that_cannot_grow_is_refused_as_not_retryable` asserts it too.

`growing::a_grant_that_shrank_is_grown_again_for_the_next_unit`
- Cause: the peer's `measured_peaks` (a newer measurement replaces recorded peaks above `outlierFactor` x newest). The test reported `peakRssBytes:1` after round 1, which erased the 3 GiB history, so round 2 needed no growth. Fix in the test only (reports the realistic 3 GiB peak). Nobody holds a claim on the broker (`repo claim who`).

Results
- `test -p semio-framework-repo-cargo-broker -p semio-framework-capacity-run-request`: broker 21 passed, run-request 15 passed (both new fixtures included).
- `repo test-file` cargo-grant TS: 20 pass, 0 fail.
- `repo test-file` admission growth TS: 16 pass, 1 fail: "a partly paid native growth ..." expects partial grants (`acquire` answering `megabytes` below the ask, then a second ask for the rest); the TS broker ignores `answer.megabytes`. That test is part of a peer's uncommitted edit of the same test file and the feature is not in `growParent`; not touched.

Not completed in this turn: reinstall and repo-cli tests
- `repo run repo-mcp:install` (needs 2048 MB) waited more than 32 minutes at `door.capacity` behind command b74464 (one job reserving 10496 MB) and the graph farm; the host never had the room ("nothing changed since the last line"). It is still queued from this session (output `🗑️generated/key-u/i1.txt`). The repo-cli tests (`only_runtime_tools every_refusal_reason every_preparation_refusal`) need the reinstalled `repo` (the compiler wrapper of that build is the installed binary), so they were not run after it.
- Delete `🗑️generated/key-u/` when done.

## Follow-up 10: the idle service grant b74464 and the "not yet resident" window

Diagnosis (`repo capacity status --json`)
- b74464 is the graph server's parent grant: operation `command`, `retainReservation`, 10496 MB reserved, `observedMegabytes: null`, admitted 6600 s before the reading; its holder is the `repo --execute-scheduled-capacity-run-v1` supervisor (17 MB resident). Its nested execs hold their own grants (`graph-farm`, 3072 MB).
- The rule that kept counting it: every shrink rule (settled retained, idle, ramp-idle, elastic, hold-and-wait `heldOf`) requires a numeric observation. A grant that is never measured (its tree is attached to another process tree or credited to another holder: `receipt/🦀️.rs` stores `observedMegabytes: null` for `overlapping`/`attached` rows) is charged its whole reservation for ever, as "reserved but not yet resident".

Change (one mechanism, in the charge chain verify-q's loaned view reads; verify-q owns `policy.rs`, `evaluate_unloaned` and `physical`, which keep charging the full reservation)
- Schema first: `memory.unobserved {afterMilliseconds, keepMegabytes, keepBasisPoints}` in the host-capacity schema; authored in the build `policy.json` as 900000 ms / 1024 MB / 2500 bp.
- TS: `unobservedHostMegabytesV1`, joined into `chargedHostMegabytesV1` (also the interactive-service branch); `heldOf` of hold-and-wait now uses the charged figure for a retained null-observed grant. Rust twin: `unobserved` in `📏️decision/💳️charge/🦀️.rs`, joined into `charged`. Excluded: measured, graph-plan, holder, graph-farm, quiet, fixed-scope grants.
- b74464 would be charged 2624 MB instead of 10496 MB (7.9 GB freed). Sizing at the source (a). I did not change the graph server's own grant: it still reserves its peak, but the ledger now ages the unmeasured idle part out after the window. Release-and-reacquire per exec or baseline-plus-growth would be a second mechanism next to the loan, which the coordinator asked to avoid.
- Tests: shared fixture `🧪️tests/unobserved.json` (young, aged, floor, floor above reservation, measured settled, graph plan, farm) run by the TS test and by the Rust test `a_reservation_that_never_became_resident_ages_out_of_the_ledger`.

Not verified, and why
- Circular block: every client evaluates the ledger with its own compiled code, so the installed `repo` still charges b74464 in full. My `repo test-file` of the new charge test, the Rust `test -p semio-framework-capacity-decision` and the queued `repo run repo-mcp:install` all wait behind b74464 (`door.capacity`, more than 40 minutes; the host spare is -575 MB with 14 GB available). The fix can only take effect through the install it is blocking. `repo capacity run` has no bypass flag.
- Needed from the coordinator: a one-time way to install (or any `repo` binary built from this tree) without the gate, or a moment when the graph server's reservation is released by its owner (not by killing it). After that the new rule frees the 7.9 GB for everything else, and the install, the charge tests and the repo-cli tests (`only_runtime_tools every_refusal_reason every_preparation_refusal`) can run.

## Follow-up 11: stage-claim test and one peak source for stage admission

1. `🪑️stage-claim` 1 of 8 ("the same stage waiting holds nothing back"): not caused by disk-o's staged `learned` need change or by the claim code. A peer's staged `policy.json` raised `memory.floorBasisPoints` 1250 to 2000 (16 GB floor 2048 to 3277 MB), so the fixture `available=4300` left only 1023 MB above the floor, below the 1536 MB build unit. The test now derives `tight` from `hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1)` plus `remoteExecutionActionMegabytesV1()` plus 100, so it no longer depends on the floor percentage. Result: 8 pass, 0 fail (`repo test-file`). `repo claim who` showed no owner.
2. One source for peaks: `cargoLargestPeakHintV1(directory)` (TS) and `largest_peak_hint` (Rust twin) read the largest record of `cargo-peak-hints` (the records the broker leaves from authored and learned sizes). `readyStageNeedMegabytesV1` takes `hintMegabytes` and counts it as one more completed run of the stage before the p90 plus margin, capped by the machine share; the readiness memory gate passes `cargoLargestPeakHintV1(hostCapacityDirectoryV1(environment))`. A hint alone sizes a stage without history; a smaller hint lowers nothing. Tests: fixture `needs` has 3 new cases (Python oracle extended), cargo-grant fixture `largestPeakHint` with a TS test and the Rust assertion.

### Follow-up 11 verification (after b74464 was released)

- `repo run repo-mcp:install` ended with exit code 0.
- TS: `🪑️stage-claim` 8 pass; `🧮️stage-need` 3 pass (3 new hint cases); charge `🧪️tests/🟦️.test.ts` 6 pass (incl. the unobserved window); cargo-grant TS 22 pass (incl. `largestPeakHint`).
- Rust: `semio-framework-capacity-decision` 3 pass (incl. `a_reservation_that_never_became_resident_ages_out_of_the_ledger`); `semio-framework-capacity-run-request` 15 pass (includes the cargo-grant Rust fixture assertions, `largest_peak_hint`).
- `semio-framework-repo-cli` `only_runtime_tools every_refusal_reason every_preparation_refusal`: 3 passed, 0 failed.
- Nothing red. Open and not mine: the admission growth TS test "a partly paid native growth..." from a peer's uncommitted edit.

## Follow-up 12: partly paid growth, deferred release, dead copy

- TS broker (`🎟️admission/🟦️.ts`, `growParent`): a grant with `answer.megabytes` below the ask counts `min(extra, megabytes)` (absent: all); the loop asks again for the rest. Releases wait for every pending `onGrowthRevoked` settlement of the broker (one shared `settling` promise), so a revocation holds back the release of every booking until the compiler settled. Admission growth suite: 17 pass, 0 fail.
- Rust broker twin (`🌱️growth/🦀️.rs`, `🛤️port/🦀️.rs`): `Booking.megabytes: Option<u64>` (the real port reports `held.megabytes`), `Grown.extra_bytes` counts `min(extra, paid)`; `Grown::release` waits (on its own thread, never blocking the caller) while any revocation callback of the account runs (`Settling`). New tests: `a_partly_paid_growth_is_counted_exactly_and_the_rest_is_asked_again`, `a_booking_is_not_given_back_before_the_compiler_settled_after_a_revocation`. `semio-framework-repo-cargo-broker` 23 pass, `semio-framework-repo-cargo-growth` 14 pass.
- Dead copy `🛤️native/🛰️broker/🌱️growth/` (🦀️.rs + 🛤️native/🦀️.rs, 163 differing lines, older): proof of no reference: the broker crate takes growth through `semio-framework-repo-cargo-growth = { path = "../../../🌱️growth/..." }` and `pub use ... as growth`; no `mod growth`, `#[path]`, `include_str!`, Cargo path, taxonomy or fixture names `🛰️broker/🌱️growth` (only historic notes of ticket 26/12/06 REPO-RUST-CONTROL-PLANE-END-TO-END mention the path). Deleted; the live `🛤️native/🌱️growth/` is the only copy.
