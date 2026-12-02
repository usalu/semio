# Snapshot reset refusal (2026-11-30)

Cause: the land overlay mirrors `.cache` (depth 3) into the frozen snapshot as real folders holding symlinks into the live `.cache`. The cache reset and the lease code derived `.cache/b/l` and `.cache/b/c` from the snapshot root and refused the symlinked `image.json` and lease `.sqlite`.

Fix (root): the state belongs to the live machine, not the mirror.
- `📸️snapshot/🟦️.ts`: the snapshot child gets `SEMIO_MACHINE_STATE_DIRECTORY` = declared state or `<liveRoot>/.cache`.
- `♻️reset/🟦️.ts`: `frozenOriginOfV1`, `ownedWorkspaceOfV1`; reset and recovery map a snapshot workspace to its original.
- Test: `♻️reset/🧪️tests/🟦️.ts` (frozen-origin law).

Proof: `repo cargo --store=shared --configuration=prototype -- locate-project` exits 0 (was exit 1); `cargo test` passes source capture and stops later at a cargo reservation message.

## Follow-up: symlinked plugins, orchestration grant, generated inputs (2026-11-30)

1. Cargo owner preparation refused `✏️s/🔌️plugins/…`: `🚉️land/🔣️.json` listed `🔌️plugins` in `overlay.heavyMembers`, so the snapshot skipped it and `landLinkWorkspaceV1` linked it to the live tree (1.3 GB, 123k files; the other members are real). Fix: `heavyMembers` is `["node_modules"]` (plugins are workspace members and are captured as real files); `snapshotThawLinksV1` (`📸️snapshot/🟦️.ts`) removes stale heavy links of existing lanes (called by capture, advance and lane refresh, so a copy never writes through a link into the live tree); the closure key of `⏩️advance` now includes the heavy list so existing bases are recaptured. Tests: `⏩️advance/🧪️tests` (thaw law), `🧪️tests` (link step keeps plugins real).
2. Orchestration refusal "needs 1536 MB, grant supplies 1659 MB": the check also requires `retainReservation`, `id` and cpu, and the message printed only the megabytes. A non-retained enclosing grant (a plain sized cargo/command grant) was inherited by `runWithFleet` and refused. Fix (`🌡️host-capacity/🟦️.ts`): an enclosing grant that is not retained is not inherited; the orchestration takes its own retained grant. The refusal text now names the failed check (`{why}`). Test: `🧪️tests/🦀️cargo-scaling` (`fleetParentGrants`, now with `inherited`).
3. Generated inputs: `📸️snapshot/🔣️.json` `excludedSegments` listed `🤖️generated`; removed (8 MB in total). `🗑️generated` stays excluded. Test: `📸️snapshot/🧪️tests` (generated inputs).

Unrelated failures seen: three fleet tests in `cargo-scaling` fail with and without these changes; `📸️snapshot/🔣️.json` has `fullVerifySeconds` while schema and advance code read `fullVerifyMinutes` (another session's change in flight).

Proof: `repo cargo … check -p semio-s-composition-laws` now passes snapshot capture, owner preparation, fetch and capacity (orchestration admitted with its own retained grant) and stops in cargo planning with `Complete original Cargo unit graph required (reference be942574)`, a separate open bug.

## Follow-up 2: unit graph, verify name, orchestration size

- `Complete original Cargo unit graph required`: `semio-s-composition-laws` has only `[[test]]` targets (`autotests = false`), so `cargo check --unit-graph` is legitimately `{"version":1,"units":[],"roots":[]}` (reproduced with plain cargo). Not a tooling fault: `check` needs `--tests`. The refusal now says so (`🕸️units/🟦️.ts`, test `🕸️units/🧪️tests/🈳️empty-selection`); the proof command is `repo cargo … check --tests …`.
- `fullVerifySeconds` vs `fullVerifyMinutes`: code and schema read `fullVerifyMinutes`; `📸️snapshot/🔣️.json` now holds `"fullVerifyMinutes": 30` (the advance test advances 31 minutes).
- Orchestration size: the flat 1536 MB reservation is now `max(1536, (300 MB + 1 MB per unit) * 1.15)` (`🦀️cargo-grant/🟦️.ts`, `cargoOrchestrationMegabytesV1`; constants in its schema, measured at 1960 MB for about 1660 units). The unit count is remembered per invocation class (`cargo:<subcommand>:<package>`) by the unit-graph capture and read at the next admission (`writeCargoUnitsHintV1`/`readCargoUnitsHintV1`), so the first run of a class still reserves the flat size. Test: `🦀️cargo-grant/🧪️tests/🎻️orchestration`.

Proof run: `repo cargo … check --tests -p semio-s-composition-laws` planned, compiled 300 units locally and offloaded 384; it stops with a genuine rustc error E0599 in `semio-plugin-instance-docs` (`📥️staging/🚪️ingress/🦀️.rs:75`, `OriginalTurnFailure` has no Display): a source bug of another change, not a tooling fault.

## Follow-up 3: a unit never runs beyond its grant

Cause (`🎟️admission/🟦️.ts`, the serial block after `grow()`): when growth timed out (`refusal.waited`, log "got no grant growth within N min") or overhead growth was tried, the broker clamped `predictedBytes` to the parent allowance, marked the unit `serial` and admitted it ("runs alone now"). A unit predicted above the grant (2291 MB against 2282 MB) therefore ran over the grant, the tree grew past it and the warden cancelled it under critical pressure. Fix: the serial rescue applies only to a cold (unmeasured) estimate that did not wait for growth, or to a unit whose own prediction fits and only the compiler overhead does not; a unit whose prediction exceeds the grant after the growth wait is refused (`parent-memory`), which the caller turns into a fleet offload or a retry, while units that fit keep running. Tests: `📈️growth` (timeout and cancelled answers now end `refused parent-memory`, never admitted). `🧊️cold-class`, `🪆️parent`, `⌛️deadlines`, `🧭️cold-external`, `🚛️beyond-host`, `⏳️waits` pass; the aggregate `🧪️tests/🟦️.ts` needs `SEMIO_TEST_ARTIFACT_DIR` and was not run.

## Follow-up 4: the client never fails a build over a `parent-memory` refusal

Path: broker refusal -> `semio-build-scheduler` (`🎟️admission/🦀️.rs`, `decode_verdict`/`main`) -> RUSTC_WRAPPER `🗃️unit-cache/📜️script.ts` (`compile`) -> cargo. Before, the scheduler exited 1 with the message and the wrapper passed the status on, so cargo failed the build. Now the scheduler tags the refusal (`[parent-memory]`) and exits 75 (`EX_TEMPFAIL`); the wrapper hands a 75 to `settleRefusedUnitV1` (`🗃️unit-cache/🔁️refused-unit/🟦️.ts`): it frees its local slot, offers the unit to the fleet (`offloadRustcUnitV1` with the beyond-host claim wait) and, while no machine takes it, queues it again every 15 s (each attempt makes the broker ask for growth again) until the grant has grown; only a cancellation ends the wait, any other status stays final. Other units keep their own slots. Tests: Rust `decodes_terminal_admission_refusals` (tag, the 2291 vs 2282 MiB case, tag survives `unreachable_broker`; 16 pass via `rustc --test`), TS `🧪️tests/🔁️refused-unit` (2291 vs 2282 MB queued until the grant grew, fleet offload, only cancellation ends it). The wrapper wiring itself was not typechecked (`repo typecheck` exceeded 600 s) nor run in a real build.
