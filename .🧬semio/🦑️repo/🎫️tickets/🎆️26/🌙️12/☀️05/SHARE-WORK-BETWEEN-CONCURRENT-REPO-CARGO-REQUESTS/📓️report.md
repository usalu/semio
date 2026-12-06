# Report: Sharing Work Between Concurrent `repo cargo` Requests

Design and diagnosis: `📓️design.md`.

Scripts:
- `duplicate-units.py`: churn diagnosis.
- `two-agent-bench.ts`: two-agent measurement.
- `bench-lanes.py`: unit work per run, attributed by the lane the run printed.
- `bench-duplicates.py`: cross-lane causes.

## 1. Key findings (measured)

Over 1.5 h of real multi-agent traffic on this host (4224 unit lookups, 8 lanes):

1. **0** compiles with the same unit key happened in two lanes. Duplicates come only from **key divergence**: 366 crates, 860 extra keys.
2. Causes in 460 concurrent cross-lane divergent pairs:
   - about 220 had a different **Cargo profile and frame**: `trim-paths` remaps and codegen;
   - 86 differed only in dependency keys (`extern`);
   - about 40 had different **feature unification**;
   - about 30 differed in build-script environment.
3. Across lanes, compiles with the same crate, the same rustc argument shape and the same source **never** shared a key: 535 of 535 pairs differ. Top causes are `env:RUSTC_WRAPPER` (184) and `roots` (58). Lane, snapshot and workspace roots leak into the key through the wrapper's sensitivity scan, so per-unit in-flight claims never fire across lanes. This is the biggest remaining lever. It is proposed as its own session ("Make Rust Unit-Cache Keys Lane-Neutral").

Merging overlapping requests into one invocation removes, by construction:
- the second Cargo process, lane, snapshot, graph and restores;
- the second link of the test binary;
- feature divergence.

It cannot remove profile divergence or lane-key leakage.

## 2. What changed

| Area | Change |
|---|---|
| `🏗️build/🗓️scheduler/🟦️.ts` and `🧬️schema/🔣️.json` | **Merge groups.** `JobRequestV1.merge {group, part}` joins the **queued** job of its group (outcome `merged`, `maxMergedParts` = 16), and the job reserves the largest part. `started` closes the group because the invocation is fixed. `completed.parts` gives per-ticket exits. New exit `split` means the merged run did not decide that part, so the ticket asks again alone. New `schedulerJobPartsV1`. |
| `🗓️scheduler/🎟️ticket/🟦️.ts` | The runner gets `ticket` and `parts` and answers per ticket. A `split` ticket, runner or watcher, resubmits alone (`onSplit`). Outcomes carry `ticket`. |
| `🗓️scheduler/🧪️tests/🐍️.py`, `🟦️.ts` | The independent oracle simulates merge groups, and the seeded random scenarios include them. Three new tests: the merge state machine, the part limit and refusal, and the client split → alone path. |
| `🧭️invocation/🗓️schedule/🟦️.ts` | `runScheduledInvocationV1` takes `merge`, hands parts to the work and returns per-part answers and `jobId`/`ticket`. New `cargoEnvironmentStampV1`, shared with `cargoFingerprintV1`. |
| `🦀️test-rust/` (new) | `repo test-rust [--no-merge] [--json] <crate>::<module>::<test>...`. It resolves the package (library crate name or package name) and the target: `--lib`, or `--test <name>` when the second segment names an integration test target. The rest of the path is an exact filter. It runs as one nested `repo cargo --store=shared --configuration=prototype -- test -p … --no-fail-fast -- <filters> --exact` inside its scheduled job, so the door snapshot, capacity, lanes and unit cache apply unchanged. Concurrent requests of one group (target kind, workspace, Cargo environment) become one invocation with every `-p` and every filter. Verdicts are parsed per test binary, and each other request gets its lines and verdict through `<scheduler dir>/test-rust/<job>/<ticket>.log`. Includes policy and schema (EN+DE texts), language-neutral vectors, an independent Python oracle and Bun tests (Ajv as the third-party check). |
| Registration | Catalogue operation and `--no-merge` flag, `--json`, `OperationName`, door light route and loader, free verb, suite `build-test-rust` and its Nx target `test-build-test-rust`. |

## 3. Verification

| Check | Result |
|---|---|
| `repo test-file 🗓️scheduler/🧪️tests/🟦️.ts` | **40/40 pass**: 3 new merge tests, and 80 seeded scenarios with merge groups equal to the Python oracle |
| `repo test-file 🦀️test-rust/🧪️tests/🟦️.ts` | **8/8 pass** |
| `repo typecheck` on all 8 changed TS files | One error in this ticket's own test, fixed. Re-check of the test-rust files: **passed**. 7 further errors are in files this ticket did not touch and are pre-existing: `🗓️scheduler/🧪️tests/🎫️submission` (`class: string`), `⏸️pause` (`command` missing), `🌡️host-capacity/🧪️tests/🛑️cancellation`, `🚪️door/📜️script.ts`. |
| End to end: `repo test-rust semio_framework_diagnostic::native_receiving::tests::null_and_absent_expected_fields_follow_the_existing_wire_owner` | Resolved to `-p semio-framework-diagnostic --lib`, compiled through `repo cargo`, ran exactly 1 test (24 filtered out): **ok** |
| Cancellation | SIGINT to a running two-agent run: both requests reported `cancelled` and exited cleanly |

## 4. Two-agent measurement

Setup: two agents, one test each, asked at the same moment while the host is saturated.
- Agent A: `semio_framework_pack_error::refusal_tests::…`.
- Agent B: `semio_framework_diagnostic::native_receiving::tests::…`.
- A blocker holds a private scheduler store, so both wait in the queue together, as under memory pressure.
- The children are real `repo cargo` runs on the shared store, under the real host capacity gate.
- Attribution uses the lanes the runs printed (`CARGO_TARGET_DIR`), inside each run's own window of the lookup log.

| | separate (`--no-merge`, today's behaviour) | **merged** |
|---|---|---|
| Merge happened | no | **yes**: B "Merged into a queued build of the same group" |
| Cargo invocations / lanes | 2 / 2 (`p4e3254`, `p081bf6`) | **1 / 1** (`p5aeede`) |
| Cargo processes in the tree | 22 | **8 (−64%)** |
| Unit executions (restores + compiles) | 201 (147 restores, 54 compiles) | **103 (17 restores, 86 compiles), −49%** |
| Crates compiled in **both** lanes (duplicate compiles) | 5 (feature or extern divergence) | **0** |
| Peak RSS of the process tree | 1605 MB | **1466 MB (−139 MB, −9%)** |
| Test verdicts | ok, ok | ok, ok (B received A's binary section and verdict) |

Caveats:
- The merged run came first and had the colder cache, so it shows more compiles (86 vs 54). Executions, processes, lanes and duplicates are the comparable measures.
- Wall times (merged 64 min, separate 52 min, and a first cold baseline of 48 min) are dominated by waits in the host gate, which was saturated all night with up to "too many disk images attached". They are not comparable.
- The first cold baseline, whose rows the store later rotated away, showed 73 cross-lane duplicate compiles. They were dominated by the per-invocation workspace frame (`args.remap`, `roots`, recorded name). Merging removes these for overlapping requests, because one snapshot and one lane serve all parts.

## 5. Follow-ups

1. **Lane-neutral unit keys** (proposed as a session): canonical remap of lane, snapshot and workspace roots before hashing, so in-flight claims and the fleet cache work across lanes and agents without overlap in time.
2. **One profile per operation across producers** (`🎚️mode/🦀️profile`). Concurrent producers compile the same crates with `trim-paths` on and off and with different codegen. This is about half of the duplicates and cannot be merged.
3. Route `repo test-file` for `.rs` files through the same merge group, so file-level Rust tests merge too.
4. Fold `two-agent-bench.ts` into `repo bench` as a probe with a duplicate-compile and peak-RSS SLO.
