# 📈️ Status (2026-11-27 11:40) and Long-Term Development-Speed Proposals

## Progress

| Area | State |
| --- | --- |
| Boot, discovery, context, search, conversation, workspace resources, prompts, jobs, typed refusals | ✅ native binary (see [📋️e2e-matrix.md](📋️e2e-matrix.md)) |
| Framework capability routing (`framework.*` via `target.artifactRef`) | ✅ source, exercised once note create works |
| `artifact_create s.note.note` | 🔧 wire grant fixed, interpreter at `opt-level = 3`; agent re-probing a rebuilt binary and profiling remaining hot spots |
| 73 plugins skipped (`label` is now a terminology matrix, descriptors still plain strings) | 🔧 `describe --all` rerunning with the two missing generator dependencies now declared |
| inference payload contracts (gis, cad, glTF) | ⏳ source done, appears with the regenerated descriptors |
| `semio-os-mcp-workspace` long tests | ⏳ dependency fixed, waiting for a quiet host to compile |
| Shell bridge UI, official publish build, full 36-step flow | ⏳ after the two items above |

## Fixed this session (beyond earlier entries in the matrix)

- `🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs`, `🛂️describe/🧪️tests/🔬️example-assets/🦀️.rs`, `🌎️hub/🗿️artifact-authority/🧪️tests/🔬️unit/🦀️.rs`: seven stray string labels left by the `LocalizedLabel` migration broke `semio-os-mcp-capabilities` and with it every server build.
- `📋️project.json` `workspace:components` now depends on `@semio-tech/flow-plugin:graph-generate` and `@semio-tech/stdio-plugin:composition-prepare`. Without them `describe --all` failed after 20–25 min on `source.unresolved-generated-module` (flow `graph_manifest`) and `source.missing-input` (stdio `🤖️generated/🧩️composition/🦀️.rs`). Three earlier attempts were lost to this.
- `closure.provider-generated-import` refusals now name the importing modules.
- Guest Core wire reserve grant (agent) and interpreter / metering crates at `opt-level = 3` in `.cargo/config.toml`.

## Expected finish

The Rust build is the critical path. A cold `describe --all` takes 20–40 min and a server rebuild 20–60 min on this host. If no new breakage from concurrent refactors appears, the descriptors land around 12:30 and note create plus the full flow around 13:30–14:30. Every concurrent refactor that breaks compilation (three so far today) adds one build cycle.

## Anticipated

- More fallout from the label migration in checked-in fixtures and JSON descriptors that `describe` does not regenerate.
- Note create may still exceed the open wall budget even at `opt-level = 3`; the agent is profiling which guest phase dominates.
- The publish build `@semio-tech/framework-os-mcp-rs:build` again competing with other agents' builds for 16 GB.

## Resource usage

- 10 cores, 16 GB RAM, load ≈ 10, about 60 MB pages free, 54 GiB disk free. The host is saturated by memory, not CPU. A third concurrent Rust build gets killed by the memory warden, so two heavy builds at a time is the real ceiling. More local agents would only add contention.
- Fleet: 15 workers registered, but offloads are mostly declined (`local-slot`), several fail their workspace stage, and some share duplicate host names. It is being built in parallel and is not usable yet, so builds run natively.
- Agents: one Sonnet agent on note create, one on the workspace tests (waiting for memory), main chat coordinating and fixing build breakage directly.

## Long-term proposals for faster development

1. **Declare generator inputs, never discover them late.** A target whose closure contains `include!`/`mod` of a `🤖️generated` path should get its producer as an inferred `dependsOn`. The native-build already knows the owner (`generatedModuleOwnersV1`); move that check into graph inference so the graph schedules the generator rather than refusing after 20 minutes. This removes the failure class fixed by hand here.
2. **Fail-fast preflight before expensive builds.** Run a cheap source closure check (unresolved modules, missing generated inputs, source boundaries, `closure.provider-generated-import`) in seconds before admitting a long build. Today every one of these surfaced only after 20–80 min of planning and compilation.
3. **Atomic schema migrations.** A schema change such as `label: String → LocalizedLabel` should ship with its regeneration in the same change: a `repo` migration-check target that compiles all dependants' tests (`cargo check --tests` on reverse dependencies) and regenerates descriptors before the change counts as done. Half-migrated trees break every other agent's build in the live worktree.
4. **Keep the main branch compiling: per-crate health gate.** A resident `cargo check` daemon over the whole workspace that publishes the currently broken crates and their last editor, so agents see "broken by in-flight edit" in seconds and do not spend a build cycle to discover it.
5. **Optimised dependencies by default in dev.** Hot loops (interpreter, metering, codecs, pack) at `opt-level = 3` through `[profile.dev.package."*"]` with an explicit opt-out list. Debug-only speed made a correct feature look broken (BUDGET_EXCEEDED) for hours.
6. **Prebuilt, content-addressed binaries for tools agents need.** `semio-os-mcp`, `describe` and `native-transpile` published to the shared cache per source digest so an agent fetches instead of rebuilding a 600 MB debug binary; together with a working fleet cache this turns 40 min into seconds.
7. **Memory-aware build scheduling across agents.** One host-wide queue (the capacity service) for heavy Rust builds with explicit RSS reservations, instead of each agent starting builds that the warden later kills. Builds should be suspended and resumed, not cancelled.
8. **Log hygiene.** Build logs of 37 MB are mostly `"stage":"running"` heartbeats. Heartbeats belong to a progress channel, and the final failure should be the last line plus a one-line summary with the refusal key, so a failed run explains itself without searching.
9. **Native MCP probe harness checked in.** `🐍️probe-flow.py` plus the native environment record (`SEMIO_PLUGIN_CATALOG`, component model manifest) should become a `repo` target (`os-mcp:e2e`) with fixtures, so each agent can run the end-to-end flow against a fresh binary with one command.
10. **Smaller crates on the hot path.** The source boundary refusals (for example `semio-framework-job-context` at 262309 of 262144 bytes) show crates growing at their limits; splitting them early keeps incremental rebuilds small.

## Update 2026-11-28 02:00

### Progress

| Area | State |
| --- | --- |
| Discovery, search, context, conversation, workspace resources, prompts, jobs, typed refusals | ✅ native |
| Note create: wire grant | ✅ fixed. The authored Infrastructure grant was 131072 items; one note open turn costs ~49 k items. The grant now funds the largest staged actor, with a law test. |
| Note create: hang | ✅ gone. Every run now answers typed (`BUDGET_EXCEEDED` / `INTERNAL`). |
| Note create: speed | 🔧 cold open needs ≥ 12 guest turns × ~34 s, against a 210 s budget. An agent has landed: budget and cancellation checks once per 1024 interpreter iterations instead of per instruction, O(1) remaining fuel, a typed cause for `Refused: None`, and the drifted first-response fixture. The rebuild and probe are pending. The 290 MB per turn is a ledger figure, not a memmove. See [🔎️guest-wire-reserve-grant.md](🔎️guest-wire-reserve-grant.md). |
| Descriptor regeneration (`describe --all`) | 🔧 attempt 6 of 6 running. Earlier attempts failed on: missing flow/stdio generated inputs (fixed generically), other agents' half-written edits (3×), build-implementation changes mid-run (exit 75), and twice an anonymous SIGTERM to the outer `repository:command`. An agent is tracing that SIGTERM: [🔎️unattributed-sigterm.md](🔎️unattributed-sigterm.md). |
| Workspace long tests, shell bridge UI, official publish, full 36-step flow | ⏳ behind the two items above |

### Fixed since the last update

- The native component build now runs every declared `[package.metadata.semio.preparation]` of its closure, reusing the `repo cargo` preparation. `describe --all` therefore no longer fails after 20+ min on missing `🤖️generated` inputs. Before this change only the playground passed `prepareCargoOwners`. See [🔎️native-build-preparations.md](🔎️native-build-preparations.md). The stopgap `dependsOn` entries are removed once a run succeeds.
- Seven stale string labels in Rust test builders broke every `semio-os-mcp` build after the `LocalizedLabel` migration.
- Operation grants in `host-operation-policy.json` and `host-driver-policy.json` are sized from the staged actor.
- `opt-level = 3` for the interpreter, job, value, actor and host wake/relay/poll crates: throughput went from ~4 M to ~13 M fuel/s.

### Expected finish

Not before the morning (≈ 08:00–10:00):
1. The note rebuild and probe take ~1 h.
2. If the 1024-iteration window is not enough, there is a further interpreter iteration.
3. `describe --all` takes ~1.5 h per attempt and has a ~50 % chance of surviving the churn.
4. After that: the publish build (~1 h), and the full flow and shell UI (~30 min).

### Anticipated

- The interpreter may need deeper work (fused metering, a cheaper dispatch loop), or the note actor's open may itself do avoidable work.
- More anonymous kills of long runs until the SIGTERM sender is attributed and fixed.
- Disk drops ~6 GiB/h with three agents building; currently 31 GiB. Old cargo lanes are pruned below 15 GiB.

### Resources

- Load is 5 on 10 cores, the host is still memory-bound, and a `describe` and an `os-mcp` build run concurrently (the safe maximum).
- Two Sonnet agents (cold-open speed, SIGTERM attribution) plus the coordinator.
- The fleet still declines most offloads, so builds stay local.

### Additional long-term proposals

11. **No anonymous kills.** Every termination the build system sends carries sender, reason key and text, and the victim prints it. Two 80-minute runs were lost without a cause.
12. **Long runs survive implementation churn.** A change to build-implementation sources during a run should apply to the next unit, not restart the whole run (exit 75 class) or kill it.
13. **Interpreter performance budget in CI.** A bench of a real cold actor open with a fixed fuel/s floor, so a slow debug path cannot be mistaken for a broken feature.
14. **Plugin open cost visible per turn.** Ledger totals, fuel and wall per turn emitted as structured progress, so diagnosing "12 turns × 34 s" takes one probe, not a day.

## Update 2026-11-28 18:50

### Progress

| Area | State |
| --- | --- |
| Discovery, search, context, conversation, workspace resources, prompts, jobs, typed refusals | ✅ native |
| Note create: out-of-bounds trap after turn 12 | ✅ root cause found and fixed. A V8 replay of the recorded host-call log (1.33 M imports) proved the interpreter bit-exact. The host's `GuestPoll` freed the resident Poll output buffer with `dealloc` and the guest freed it again on `close-actor-output` (a double free that corrupted dlmalloc). Fix: `Phase::after_decoded_output(resident)` in `🖥️host/🔁️poll/🦀️.rs`, plus a two-engine law test. See [🔎️guest-wire-reserve-grant.md](🔎️guest-wire-reserve-grant.md). |
| Note create: second failure | 🔧 with the trap gone the open runs 770 s and then answers `plugin.command-cursor-mismatch` (`pageIndex` 0 vs retained owner 1). Under investigation. |
| Note create: speed | 🔧 the guest itself is cheap: V8 runs the whole 770 s session in 3.4 s (≈ 5 G instructions). The interpreter does 25–30 M instructions/s, 200–500× slower than V8. Its hot spots are `advance_scalar` (40 %), return-budget fuel (12 %), control admission (9 %) and memmove (6 %). Fitting the 210 s budget needs ≥ 4× interpreter throughput. |
| Descriptor regeneration (`describe --all`) | 🔧 attempt 3 has been running for 50 min. Attempt 1 died on an `ENOENT` (another agent moved `🏗️native-build/💾️storage/🍎️image/🔄️rotation` mid-run). Attempt 2 died on a stale `Cargo.lock` capture (`--locked`, a dependency added without a lock update). |
| Workspace long tests, shell bridge UI, official publish, full 36-step flow | ⏳ behind note create and the descriptors |

### Fixed since the last update

- The double free in the host poll protocol described above.
- A conformance law for crate preparations: every Rust crate that reads a `🤖️generated` file through `#[path]` or `include!` declares its preparation. Seven declarations were added, and four wrong ones (TS-only generators) were reverted.
- Stale build owners `semio-s-artifact-norm-en1992-probe-a/b/c` were removed from `📋️build-owners.json`, and the stale-manifest load now reconciles them.
- The anonymous SIGTERM came from the memory warden's overdue cancel. Foreground runs that keep making progress are now only suspended and resumed, and every kill names its sender.
- `🗑️generated` was deleted by an unknown party at 12:10. The retry loop now survives that, and the lost binary and environment files were rebuilt.

### Found, still open

- `semio-plugin-host-poll` is over its Rust source boundary (273 584 of 262 144 bytes), so `repo cargo test` refuses its tests before compiling. The crate needs a split.
- 73 plugins are still skipped until the descriptors regenerate (`vcs`, `wfc`, `writer`, … decode as plain strings).

### Expected finish

- Descriptors: about 20:00 if attempt 3 survives. Otherwise one more ~1.5 h cycle.
- Note create inside 210 s: needs the cursor-mismatch fix (one rebuild, ~1 h) and a 4× interpreter speed-up. That is a multi-hour item, realistically tomorrow morning.
- Publish, full flow and shell UI: about 2 h after both.

### Anticipated

- More interpreter work (fused metering per basic block, a cheaper dispatch loop, fewer return-budget checks), or JIT-free superinstructions.
- More mid-run churn from other agents (ENOENT, lock drift). Each one costs one describe cycle.
- Disk: 27 GiB free. Caches are pruned below 15 GiB.

### Resources

- The host is memory-bound: ≈ 80 MB of pages are free, while load is only 3.7 on 10 cores. Running more than two concurrent Rust builds gets them suspended by the warden, so CPU stays idle by design.
- Agents: one Sonnet agent on note create (rebuild gw18 compiling now), one read-only Haiku agent on the cursor mismatch (source analysis only, no build), and the coordinator. The workspace-tests agent has finished.
- The fleet still declines offloads, so nothing is offloaded.

### Additional long-term proposals

15. **Differential replay as a standard tool.** Record host import/export logs per actor turn, and replay them in V8 or Wasmtime with one `repo` target. This turned a two-day "interpreter or guest?" question into a 3 s answer and should exist for every guest bug.
16. **Ownership types at the guest ABI.** Resident and owned buffers should be distinct typed handles in the host protocol, so a double release cannot be expressed. That would have prevented the trap entirely.
17. **Source-boundary alarms before the limit.** Warn at 80 % of the crate source boundary so splits happen before tests become unrunnable (`semio-plugin-host-poll` is at 104 %).
18. **Lock-file freshness gate.** A cheap `cargo metadata --locked` preflight on every manifest edit, so a dependency added without a lock update fails the editing agent's run, not everyone else's 1.5 h describe.
19. **Generated folders are not shared scratch.** Mark ticket `🗑️generated` folders as owned by the ticket, so cleanup tools from other agents leave them alone.

## Update 2026-11-29 02:00

- ✅ Command cursor mismatch: the host batch driver accepts `CommandPending` at the held page or at the terminal ([🔎️command-cursor-mismatch.md](🔎️command-cursor-mismatch.md)). 5 of 5 driver tests pass.
- ✅ `semio-plugin-host-poll` was split into core, `-events` and `-session`, each under its source boundary. The tests pass 2 + 4 + 15, including the double-free law ([🔎️host-poll-split.md](🔎️host-poll-split.md)).
- ✅ A failed Cargo preparation now keeps the head and the tail of its output (`🗂️workspaces/🦀️cargo/🟦️.ts`, `preparationDiagnosticV1`). Before, the cause was cut off and only the stack survived.
- ✅ Describe attempt 5 died on `process.source.boundary-exceeded` for `semio-s-artifact-raster-raster-editor`, 4 bytes over. I removed the dead `🌉️wasm` tombstone module, which was a doc-only file about a deleted bridge.
- 🔧 Interpreter throughput (≥ 4×) for the note open: the agent is iterating.
- 🔧 `describe --all`: attempt 6 is running.
- Proposal 17 (warn at 80 % of the source boundary) was confirmed three times today: host-poll, raster editor and interpreter.

## Update 2026-11-29 04:00

- ✅ Interpreter throughput step 1 (burst executor, windowed fuel, ControlTable): real guest 30.5 → 38.7 M fuel/s; note create now `BUDGET_EXCEEDED` at 212 s (was 596 s timeout). See [🔎️interpreter-throughput.md](🔎️interpreter-throughput.md).
- 🔧 Three parallel Sonnet agents on the remaining hot spots: host post-turn history capture (~30 %, [🔎️history-capture-cost.md](🔎️history-capture-cost.md)), guest fixed per-poll overhead (~280k instr/poll, [🔎️guest-poll-overhead.md](🔎️guest-poll-overhead.md)), interpreter control ops in burst + the 6 failing instance tests + the interpreter boundary split.
- 🔧 Describe attempt 6 running (raster boundary fixed); workspace test compile re-checked.

## Update 2026-11-29 10:30

- ✅ Interpreter burst covers control/calls/memory/i64: ~50 M fuel/s end to end (interpreter alone ~128 M). Instance tests 14/14, core laws 26/26; interpreter crate back under its boundary.
- ✅ Origin lookup: digest-folding hasher, resolve's own share ~27 % → ~2 % ([🔎️instance-origin-resolve.md](🔎️instance-origin-resolve.md)).
- ✅ History capture: one native entry per dispatch, ~4.5 s → ~1.5 s per turn ([🔎️history-capture-cost.md](🔎️history-capture-cost.md)); next: validate once, delta rows.
- ❗ Probes still ran the stale 2026-11-25 note guest; the dev-launcher rebuild (3.4 h) installed no `s.note.note`. A dedicated agent now builds the guest from current sources ([🔎️fresh-note-guest.md](🔎️fresh-note-guest.md)).
- ❗ Describe attempt 6 was SIGINT'd externally; the rerun hit `semio-framework-3d-brep-boolean` at 4033/4000 lines. Loop stopped; an agent splits the crate and fixes the stale `guest-input-slot.rs` test.
- Latest note create: 40 turns / 15.67 G fuel in 226.6 s (budget 210 s).

## Update 2026-11-29 10:45 (progress report)

### Progress

| Step of the end-to-end path | State |
|---|---|
| Native `semio-os-mcp` starts, lists tools, `capabilities_*`, `context_resolve`, non-artifact tools | ✅ working (earlier updates) |
| Note create: guest trap (host double free in `GuestPoll`) | ✅ fixed, V8-differential proven |
| Note create: `plugin.command-cursor-mismatch` | ✅ fixed (`CursorShape::Pending`), test 5/5 |
| Note create within 210 s | 🔧 226.6 s / 40 turns on the stale guest; fresh guest being built |
| Descriptor regeneration (`describe --all`) → remove stopgap `dependsOn` entries | 🔧 blocked by `semio-framework-3d-brep-boolean` boundary (agent splitting) |
| `semio-os-mcp-workspace` long tests | 🔧 blocked by stale `guest-input-slot.rs` test (agent fixing) |
| Official publish `repo run @semio-tech/framework-os-mcp-rs:build`, native flows `flow-no-artifact`, `flow-e2e` | ⏳ after the above |

Speed-ups on the note open:

| Lever | Before | After |
|---|---|---|
| Interpreter (burst executor, windowed fuel, ControlTable, burst control/calls/memory/i64) | 30.5 M fuel/s end to end | ~50 M end to end, ~128 M interpreter alone; synthetic 160–178 M |
| Host post-turn history capture (one native entry per dispatch, validate once per entry) | ~4.5 s/turn, ratio to interpreter 1.5 | ~1.4 s/turn, ratio 0.41 |
| Origin lookup (digest-folding hasher) | ~27 % self share of lookups | ~2 % |
| Guest (fresh build: empty-Poll fast path, O(1) remaining fuel, batched encode/retire) | 8.1 G fuel (stale guest) | estimated ~2 G, measured once the fresh guest probe lands |

### Fixed since the last report

- Host-poll crate split (`semio-plugin-host-poll-events`, `-session`) under its boundary; raster editor tombstone removed; preparation diagnostics keep head and tail.
- Six stale interpreter instance tests updated to the pool-based metering; interpreter crate back under its boundary.
- `semio-framework-dsl-record-ownership` compiles again.
- Old background watchers stopped; lower-priority workspace compile stopped to free memory.

### Problems faced

- **Stale guest.** Every probe ran a 2026-11-25 guest copy, so guest-side fixes in the sources never reached the measurement. The dev-launcher rebuild took 3.4 h and installed no `s.note.note`.
- **Memory-bound host.** 16 GB, ~3 GB free, warden at danger, builds wait 20–40 min in `door.capacity`; one test waited 37 min for 1.5 GB.
- **Describe is fragile and slow.** ~3.5 h per attempt; attempt 6 was killed by an external SIGINT (exit 130) with no reason given; reruns die on other crates crossing source boundaries.
- **Concurrent churn.** Half-written edits by other agents broke unrelated crates during builds (`semio-plugin-interaction`, `document-media`, `instance-app`, `dsl-record-ownership`, a cancel retirement file).

### Expected finish

- Fresh guest probe: within ~2–4 h, dominated by the build queue. If the fresh guest's estimated 4× lower fuel holds, note create fits 210 s with margin.
- Brep split + workspace test fix: ~1–2 h; then describe restarts (~3.5 h).
- Publish + `flow-no-artifact` + `flow-e2e` + wrap-up: ~3–5 h after describe passes.
- Realistic end to end: **2026-11-29 evening to 2026-11-30 morning**, provided no new boundary breach or external kill hits describe.

### Anticipated

- If the fresh guest still misses 210 s: the next levers are the guest's one-effect-per-crossing admission (return-escrow owner), `OriginalReturnBudgetSnapshot::remaining` and `memmove` in capture, and a predecoded instruction stream in the interpreter.
- Further source-boundary breaches in other agents' crates during describe (the instance crate is at 31/32 files, raster editor at 99.8 %).
- Delta capture needs a ledger law for zero deltas: a design ticket, not a quick change.
- `guest poll: original unit reached its deadline` seen once under churn; re-checked with the fresh guest.

### Resources

- **Agents:** Opus coordinates; Sonnet agents ran in parallel on disjoint areas (interpreter, host capture, origin lookup, guest overhead, fresh guest, boundary/test fixes). Two are active now; more would not help because they would only queue for memory.
- **CPU:** 10 cores, load ~6; not the limit.
- **Memory:** the binding limit (16 GB, ~5 GB held by the app and the fleet daemon, warden suspending builds). I keep one heavy cargo per agent and stop lower-priority builds so the critical path gets memory.
- **Disk:** 32–41 GiB free; no cleanup needed.

### Additional long-term proposals

20. **Guest artifacts are build outputs, never copied fixtures.** Native probe environments should reference the guest component through the build graph (content hash of current sources), so a probe can never run a stale guest silently; the probe prints the guest's source hash.
21. **A fast, scoped guest build target.** One `repo run <plugin>:component` that builds exactly one plugin's wasm in minutes, instead of the multi-hour dev launcher that rebuilds everything and may drop plugins.
22. **Incremental describe.** `describe` per plugin, cached by content hash, so one crate's change does not cost 3.5 h and one boundary breach elsewhere does not fail the whole run.
23. **Boundary checks at edit time.** Run source admission for the edited crate on file save (or at ticket close), so breaches are caught by the author, not by the next agent's long run.
24. **Memory reservations per agent session.** The capacity service should give each active agent session a guaranteed minimum slot and preempt batch work of idle sessions, so a critical-path test never waits 37 min.
25. **Benchmarks of the real open in CI.** A recorded host log replayed against the interpreter and host capture with fuel/s and per-turn wall floors, so regressions are caught without a full native probe.
26. **Metering laws designed for incremental work.** Ledger laws that define zero-delta and span charges up front make caching and delta capture provable instead of blocked.

## Update 2026-11-29 18:15

- ✅ Descriptors are regenerated: every checked-in `🧩️component/🔣️.json` now carries the `label` terminology matrix. The 73 plugins are still skipped, but only because the published `semio-os-mcp` predates `LocalizedLabel`. The gateway of this session is building the owned native publication now.
- ✅ Handshake on a quiet host: `initialize` at 1 s, `list_changed` and 28 tools at 17 s ([🐍️probe-handshake.py](🐍️probe-handshake.py)).
- ❗ Under contention, a probe got no answer to `tools/list` for 240 s, although DiscoveryHold promises an answer within 20 s. A Claude Code session in that state shows no semio tools: this session's client has resources but no tools. An agent is fixing the gateway ([🔎️gateway-discovery-hold.md](🔎️gateway-discovery-hold.md)).
- 🔧 Fresh note guest: the build failed on the compiler broker (an estimated 5411 MiB against a 4446 MiB parent grant). An agent is fixing the grant sizing ([🔎️fresh-note-guest.md](🔎️fresh-note-guest.md)).
- 🔧 `semio-os-mcp-plugin-runtime`: one failing sqlite guest-input-slot test (`encoder retirement exceeds original physical grant`). An agent is on it ([🔎️sqlite-input-slot-retirement.md](🔎️sqlite-input-slot-retirement.md)).

## Update 2026-11-29 18:45

- ✅ The rebuilt publication swapped in behind the live Claude Code client. The semio tools appeared through `list_changed`, without a client restart.
- ✅ The client sees all 28 tools. `context_resolve`, `capabilities_search` (note: 42 capabilities) and `inference_list` (76 declared inferences: gis, procedural, stdio glTF …) work, so the label-matrix descriptors load.
- ✅ Gateway discovery bound fixed: every discovery answers within 20 s in every state, and list_changed follows a late real answer. 66/66 gateway journeys pass ([🔎️gateway-discovery-hold.md](🔎️gateway-discovery-hold.md)).
- ✅ Compiler broker follows the live parent grant instead of the grant it saw at start ([🔎️fresh-note-guest.md](🔎️fresh-note-guest.md)). The note component rebuild is running.
- 🔧 `artifact_create s.stdio.txt` answers `PLUGIN_UNAVAILABLE` (no component model yet), and the launcher is building the stdio model on demand.
- 🔧 The remodel descriptor is the only stale one, and its describe is running ([🔎️descriptor-audit.md](🔎️descriptor-audit.md)).
