# HRM (hermetic laws, test-file failure output, gate ring) - 14 Dec 19:20

## Update 19:4x (coordinator: freeze does not cover framework .rs; items 1 and 3 implemented, NOT compiled)
Written, no cargo run (waiting for `FLIGHT 84b LANDED hh:mm`):
- job `⏱️context/🦀️.rs` (one batched pass): allocation-free 8-entry gate ring (`SILENT_GATE_RING_CAPACITY`, consecutive duplicates collapsed, `silent_gate_ring()`), owner chain (`note_silent_gate_owners(format_args!)`, 192 bytes, fixed buffer), `silent_gate_text()` now appends ` ring=[a>b]` and ` owners=[..]`, `clear_silent_gate()` clears detail/ring/owners always; `LawHygiene` RAII guard (nesting, resets on drop also while panicking, clean drop panics when a registered reset discarded parked items) plus `register_law_reset(name, fn()->usize)` fixed 16-slot registry (no heap, so the invocation-failure heap-balance laws are unaffected).
- job `🧪️testkit/🦀️.rs`: `issue_initiating_event` registers a reset for `ISSUED_EVENT_STOCKS`.
- plugin testing caller `🦀️.rs`: `OriginalFixtureCaller` holds a `LawHygiene` (so Scope inherits it) and registers a reset for `FIXTURE_DEADLINE_AFTER_READS`.
- flow host-close `🦀️.rs`: parking registers `discard_parked` (drains once more, forgets and counts the refused ones), so a law that ends with a custody parked fails.
- host-event-routing `🦀️.rs`: the `lease-source-pending` skip is removed; every reason is noted, and `Lease::owner_chain(key,pending)` (Display, `holder=self|other|none queued=<n>|none waiting=<n> source_pending=<b>`) is noted as owner chain. Vectors: new op `ownerChain` and script in `🧪️tests/🔣️.json`, arm in `🧪️tests/🦀️.rs`.
- Laws (budget tests): ring + owner chain bounds, panicking law followed by a clean one (gate, ring, owners, registered state all clear), clean law with a parked survivor fails its guard.
- Cross-check against a third-party library for the ring is not done; the ring is trivial std code.
Still unverified by running: all of the above; compile errors are possible. Item 2 (🦑️repo test-file failures) waits for the strict VIEW READY.
INSTALL REQUEST HRM (after FLIGHT 84b LANDED): `repo cargo ... test -p` semio-framework-job (budget laws), semio-os-flow-host (cold-retirement), semio-plugin-testing-caller, the host-event-routing crate (lease law); guests rebuild because job/context changed.

## Update 19:5x: item 2 (FLIGHT 84c VIEW READY 19:35)
- `🔬️test-file/🩻️failures/🟦️.ts` (new): `testFileFailuresV1(mode,output)` returns up to 8 failing tests (name <= 160, detail <= 400, first 4 detail lines) plus an omitted count, for bun, vitest, cargo and go output, ANSI stripped.
- Schema first: `Row.failures` (maxItems 8) and `failuresOmitted` in `🧬️schema/🔣️.json`; `testFileResultV1` fills them from a failed row's tail; `renderTestFileResultV1` prints `FAIL name: detail` / `FEHLGESCHLAGEN ...` and a more-line; texts `row.failure`, `row.failures-more` en/de.
- Verified by running plain `bun test ./🟦️.ts` in `🩻️failures/🧪️tests`: 6 pass / 0 fail (real bun output cross-check against bun's own fail count, cargo fixture, bounds equal schema, schema validation, en+de render). Existing `🧪️tests/🟦️.ts` run with plain bun: 54 pass, 2 real fails unrelated to this change (Python-reading route parity; vitest workspace-root routing refusal) plus the intentional "fails on purpose" fixtures; not checked against a clean tree.
- Limits: failures come from the kept tail (8000 chars), so a failure earlier than the tail is not named; the Rust twin `🧭️runner/🦀️.rs` was not touched (no row schema consumer found there).

## Done
- Read-only research only. No product file edited, no cargo, no `repo run/test-file/typecheck` started by this lane (FLIGHT 84 / 84b flying, no real VIEW READY line; the 19:08 line "FLIGHT 84 LANDED 19:08 rc=1, nothing flew" matches the landing pattern but 84b is flying, so the freeze was kept).
- Findings and designs below, ready to implement at VIEW READY.

## Findings

### 1 Non-hermetic Rust laws
Thread-locals that can leak between laws on one test thread (all under 🧰️framework):
- job `⏱️context/🦀️.rs`: `SILENT_GATE`, `SILENT_GATE_DETAIL` (cleared only by `StepContext::clear_silent_gate`).
- flow `🖥️host/🏁️host-close/🦀️.rs`: `PARKED` (`FlowHostCloseRefusal::parked()` already counts it, but nothing drains or asserts it).
- plugin `🚪️io/🛂️authority/🦀️.rs`: `PARKED` (wasm32-p2 only; not relevant to native laws).
- job `⏱️context/🧪️testkit/🦀️.rs`: `ISSUED_EVENT_STOCKS`.
- plugin testing `🎟️caller/🦀️.rs`: `FIXTURE_DEADLINE_AFTER_READS`, `UI_ARENA`.
- plugin testing `🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading`: `ACTION_TURN_GATES`.
- reactor `🏃️runtime/🧰️ops/🧾️typed-operations`: `SILENT_TYPED_OPERATION_UNITS`.
- No thread-local named AWAITING_INPUT exists in .rs; `AwaitingInput` is a `PluginLifecycleStep` variant (retained-command full-operation), so that leak is via the gate slot noted at `worker:awaits-next-outcome`.
- `OriginalFixtureCaller` (`🔌️plugin/🧪️testing/🎟️caller/🦀️.rs`) has no `Drop`; only `OriginalFixtureScope` has one, and its panic branch drops without clearing any thread-local.

Design: one `FixtureHygiene` RAII guard in the caller crate, created by `OriginalFixtureCaller::admit()` and `OriginalFixtureScope::admit()`. Each owning crate exposes a `reset_for_law()` / `drain` entry (job: clear gate + detail + issued stocks; flow: `FlowHostCloseRefusal::drain_parked_for_law()` returning the count; caller: deadline arm). Guard `Drop` always resets; when not panicking it asserts parked count == 0 and gate ring empty-or-cleared. Law: a `#[should_panic]`-free pair using `std::panic::catch_unwind` that parks a refusal and notes a gate then panics, followed by a clean law asserting `parked()==0` and `silent_gate_text()=="gate=none"`.

### 2 `repo test-file` output
Rows already carry `tail` and counts (`🔬️test-file/🟦️.ts`: `testFileBunCountsV1`, `testFileVitestCountsV1`; `🧭️runner/🟦️.ts`: `testFileCargoCountsV1`; rendering in `renderTestFileResultV1`, texts `🔬️test-file/📖️texts/🔣️.json`). Design: schema-first add optional `failures: [{name, detail}]` (max 8 rows, name <= 160 chars, detail <= 400 chars, plus `failuresOmitted` integer) to the Result row in `🔬️test-file/🔣️.json`; new pure extractor `testFileFailuresV1(mode, output, limits)` beside the count parsers: bun/vitest (`(fail) name`, first `error:`/`Expected/Received` lines), cargo (`---- name stdout ----` block, first `assertion`/`left:`/`right:`/panic line, plus the `failures:` list); limits in the policy JSON; texts `row.failure`, `row.failures-more` en/de; renderer prints them under the failed row. Language-agnostic vectors json with real bun and cargo outputs; cross-check against bun's own `(fail)` list. Rust twin in `🧭️runner/🦀️.rs` if the schema generates it.

### 3 Silent gate first-note-wins
Concrete cause: `🧵️instance/🏁️close-maintenance/...`/`📨️dispatch/📥️staging/📣️host-event-routing/🦀️.rs` line ~87 explicitly skips noting `"lease-source-pending"` (`if reason!="lease-source-pending"{cx.note_silent_gate(..)}`), so the first noted gate becomes `route-cache-busy`. Design: bounded ring (capacity from a schema constant, 8) in `SILENT_GATE`; `note_silent_gate*` always appends (first-wins slot kept for the existing text), `silent_gate_text()` adds `ring=[g1>g2>...]`; remove the skip above; add `CommandLease::owner_chain()` (holder + queued waiters) and note it as detail so the report names the blocking owner chain. Update the budget law (`🧵️job/⏱️budget/🧪️tests/⏱️budget/🦀️.rs`) which asserts first-wins, and add ring-overflow and always-noted laws.

## Not done
Everything above is design; nothing is written to product files and nothing was run.

## INSTALL REQUEST
HRM: after a VIEW READY flight, Rust crates to compile and test: semio-framework-job (ring, hygiene reset), semio-flow host-close, semio-plugin-testing-caller, plugin instance host-event-routing, and the repo test-file TS (bun) tests; no install needed before the Rust edits exist.
