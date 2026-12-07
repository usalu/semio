# 🔎️ Carve plan: `semio-plugin-host-poll-session` (rustc 4124 MB > 4096 MB final ceiling)

Planning only. Nothing built, no source edited. Line counts read 2026-12-06 (peers edit concurrently; re-read before acting).
Base path `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll`.

## 1. Which unit peaked

`unitBudgetKindV1` (`🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts`) gives `final` (4096) only to `cdylib|bin|dylib|staticlib` and to a `--test` executable (counted as `bin`); a `library` unit is capped at 1536. A 4124 MB peak "against the final-link ceiling" is therefore the **`--test` executable** of crate `semio_plugin_host_poll_session` (target `host`), not the lib. The lib alone (1 171 dense lines) cannot be the driver: the test executable adds `wasmtime` + `cranelift` through `semio-plugin-interpreter-runtime` (dev-dep) and monomorphizes the whole session machine again for test receivers.
Confirm before editing: `repo` ledger row for `semio_plugin_host_poll_session|host|...|bin` (one number decides plan A vs. B below).

## 2. Module tree (crate `semio-plugin-host-poll-session`, lib path `🎛️session/🦀️.rs`)

| File (under `P/🎛️session`) | Lines | Content |
|---|---|---|
| `🦀️.rs` | 599 | `GuestPollSession<T,R>` (struct l.61, 1 wide struct of ~35 fields), `new/open_step/with_native_step/receive_state_step/take_failure_step` (l.69-121), `GuestPollSessionInput` + `JsonWriteSource` impl (l.123-127), `next_input_step/input/event_input/with_frozen` (l.129-163), `acknowledge` (164-244), `advance_native` (245-291), `drive_step/drive_inner` (292-399), `close_step/close_inner/close_slice` (400-490), `Drop`, free helpers (496-515), inline `mod tests` (517-599, 2 wasm tests) |
| `⚠️failure.rs` (`mod failure_service` via `#[path]`) | 427 | `FailureStep` (26 variants), `InputRefusal{Open,Crossing,Crossed}`, `crosses_failure_service`; `failure_service_step` (l.36-258), `receive_failure_bytes`, `clear_failure_call`, `advance_failure_result_step` (287-385), `copy_fault_bytes`; test `input_refusal_crosses_the_failure_service_then_settles` (reads `input-refusal.json`) |
| `../🧪️tests/🦀️.rs` (`#[path]` `mod poll_tests`, cfg(test)) | 625 | 13 `#[test]`s, `exercise_poll`, wasm fixtures via `semio_plugin_interpreter_runtime::{OwnedRuntime,channel_fixture}`, `GuestPoll<bool,GuestPollNoReceiverState>` / `KernelPollOutput` instances |
| `../🧪️tests/🔁️phase/🦀️.rs` | 15 | test of `Phase::after_decoded_output` (belongs to `semio-plugin-host-poll`) |
| `close.json`, `receiver.json`, `input-refusal.json` (+ `.schema.json`, `close.test.ts`, `receiver.test.ts`) | - | language-agnostic laws; `close.*` belongs to the close slice, `input-refusal.json` to failure |
| Sibling crate `P/🦀️.rs` (`semio-plugin-host-poll`) | 586 | `Phase`, `GuestPoll<T,R>` (public fields), `GuestPollFailureReceiving`, `GuestPollNoReceiverState`; `P/⚠️failure/🦀️.rs` (45, `failure_fields`, `impl GuestPoll` failure helpers, mod of this crate) |
| Sibling crate `P/📥️events/🦀️.rs` | 124 | `semio-plugin-host-poll-events` (the precedent: input-side types already carved out) |

Dependency edges today (session): poll, poll-events, actor-failure, kernel, kernel-identity, actor, job, job-native-decode, pack-json, pack-json-output-receiving, value, value-native-owned, guest-contract, guest-runtime, post-turn-relay, wake, async. Dev: os-kernel, job[testkit], trace, interpreter-runtime[testkit], serde_json, `wasmtime 47.0.3[cranelift]`.

## 3. What drives compile memory (concrete)

| Driver | Where | Effect |
|---|---|---|
| Whole-crate generic monomorphization: every method is `impl<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving> GuestPollSession<T,R>`; test unit instantiates `<bool,GuestPollNoReceiverState>`, a local `Receiver` and `KernelPollOutput` variants (tests l.422-625), each re-monomorphizing ~1 100 lines plus all `GuestPoll<T,R>` helpers from `semio-plugin-host-poll` | lib + tests | largest multiplier; the lib unit instantiates none (generic, never instantiated), the test unit instantiates 2-3x |
| Closure nesting generics: `dispatch_operation_step(.., \|cx\| cx.with_original_retirement(\|cx\| producer.with_native(cx, \|home,cx\| home.with_native(cx, \|runtime,instance,_,poll,cx\| ..))))` (14 `with_original_retirement` sites in lib+failure) | `⚠️failure.rs` l.28-258, `🦀️.rs` | each site is 3-5 nested unique closure types that each capture `&mut next`, `&mut self.*` borrows; borrowck/MIR/LLVM size is superlinear in nesting |
| Two giant match fns over `FailureStep` (26 variants): `failure_service_step` 223 lines, `advance_failure_result_step` 99 lines, plus `acknowledge` 81, `drive_inner` 96, `close_inner/close_slice` 91 | failure + main | huge MIR bodies with many live borrows; one codegen unit each, not splittable by cgu |
| Wide types: `GuestPollSession` ~35 `ManuallyDrop<Option<..>>` fields, `GuestPoll` ~40 pub fields of `ControlledRetirement<..>`/`OriginalJsonOutputSource<T>` | struct defs | large layout/drop-glue/`size_of_val` computations repeated per instantiation (`failure_fields(cx,&[size_of_val(..)])` everywhere) |
| Dev-dep `wasmtime[cranelift]` + `interpreter-runtime` pulled into the same test executable link | tests | not rustc-front memory of this crate, but dominates final test-bin link/codegen; tests cross-instantiate runtime generics (`OwnedRuntime`, `OwnedGuestInstance`) |
| Macro expansion | none; only `include_str!` and `assert!`/`matches!`; not a driver |

Conclusion: tests (monomorphization x3 + wasmtime) are the lever; the failure machine is the second (nesting + match size); the plain lib is already fine.

## 4. Proposed split (3 new crates, no cycles; mirrors `split-tests` carvings and `📥️events`)

| # | New package | Path (relative to `P`) | Role |
|---|---|---|---|
| A | `semio-plugin-host-poll-session-tests` (lib name `semio_plugin_host_poll_session_tests`) | `🧪️tests/📦️packages/🦀️rust/` (lib path `../../🦀️.rs`, existing file) | all 625 lines of `🧪️tests/🦀️.rs` + `🔁️phase` test + inline `mod tests` (l.517-599) as integration tests of the public session API; owns the dev-deps wasmtime, interpreter-runtime, os-kernel, trace, job[testkit] |
| B | `semio-plugin-host-poll-session-failure` | `🎛️session/⚠️failure/📦️packages/🦀️rust/` (lib path `../../⚠️failure.rs` moved to `🎛️session/⚠️failure/🦀️.rs`, laws `input-refusal.json` move beside it) | `FailureStep`, `InputRefusal`, `crosses_failure_service`, `copy_fault_bytes`, `receive_failure_bytes`, `clear_failure_call`, and the two step machines |
| C | `semio-plugin-host-poll-session-close` | `🎛️session/🔚️close/📦️packages/🦀️rust/` (lib path `../../🦀️.rs`; moves `close.json`, `close.schema.json`, `close.test.ts`) | `close_step/close_inner/close_slice` (l.400-490) |

`semio-plugin-host-poll-session` remains: `GuestPollSession` struct, open/input/acknowledge/advance/drive, `GuestPollSessionInput`, `Drop`, plus `pub use` re-exports of the moved public items (explicit, per CLAUDE.md). Optional D (only if B+C do not fit): `…-session-input` for `GuestPollSessionInput` + `event_input` (pure, deps pack-json, kernel-identity, poll-events, kernel; l.123-163), directory `🎛️session/📥️input/`.

### Moves of private state (the real work of B and C)
`failure_service_step` and `close_*` are `&mut self` methods over private fields. Do not use a trait or generics for this (adds monomorphization). Instead, in each new crate define a concrete borrow frame, built by the session at the call site, e.g. in B:

`pub struct FailureFrame<'a,T,R>{pub driver:&'a mut GuestRelayWakeDriver, pub producer:&'a mut Option<OriginalNativeLease<NativeInstanceHome<GuestPoll<T,R>>>>, pub history:&'a mut Option<OriginalNativeLease<GuestIssuedHistoryHome>>, pub fault, pub fault_input, pub fault_id, pub failure_step, pub input_refusal, pub capture, pub guest, pub actor_fault_bytes, pub actor_fault_place}` and `pub fn failure_service_step<T,R>(f:&mut FailureFrame<'_,T,R>)->Result<bool,GuestRelayAdmissionFailure>`. `ManuallyDrop` wrappers stay in the session; the frame takes `&mut Option<..>` via `&mut **field`. `close` frame analogous (driver, producer, history, fault, next_place/next_result, diagnostic, close_phase, closing/closed, receiver callback `&mut impl FnMut`, which stays generic and is the only generic crossing the boundary).

### Public items that move
| Item | From | To | Visibility change |
|---|---|---|---|
| `FailureStep`, `InputRefusal`(+`after_start/after_resume/settled`), `crosses_failure_service` | session `mod failure_service` | B | `pub(super)` -> `pub` (re-exported privately by the session via `use semio_plugin_host_poll_session_failure::{..}`) |
| `failure_service_step`, `receive_failure_bytes`, `clear_failure_call`, `advance_failure_result_step`, `copy_fault_bytes` | `impl GuestPollSession` | B free fns on `FailureFrame` | `pub` in B |
| `close_step` body (`close_inner`, `close_slice`) | session | C (`CloseFrame`); `GuestPollSession::close_step` stays as the public one-line delegate | `pub` in C |
| `GuestPollSessionStatus` | session | **stays** (C needs it, so move it to the lowest shared crate): put it in `semio-plugin-host-poll` (`P/🦀️.rs`) next to `GuestPollStatus` and re-export from session | `pub`; session `pub use semio_plugin_host_poll::GuestPollSessionStatus` keeps the downstream path valid |
| `fixture_*` accessors (5, `#[cfg(test)] pub(crate)`) | session | stay, but become `pub` behind feature `testkit` of session (tests crate A enables it) | feature gate |
| `phase_sample`, `session_metadata`, `settle_next_round`, `retire_scalar_failure_step`, `receive_poll_turn_failure_step`, `PollTrace`, `PollAcknowledgmentTrace` | session | stay (shared by main + close; if C needs them, move to B's sibling in `semio-plugin-host-poll` as pub fns) | `pub` if moved |

### Cargo.toml edges (new)
| Package | Depends on |
|---|---|
| B `-failure` | poll, actor-failure, guest-runtime, post-turn-relay, wake, kernel-identity, framework-{actor,job,value,value-native-owned,async}, guest-contract (the subset the moved code imports; `serde_json` dev only) |
| C `-close` | poll, `-failure` (it resumes the failure service during close), actor-failure, guest-runtime, post-turn-relay, wake, framework-{actor,job,value,pack-json-output-receiving,job-native-decode}, `serde_json` dev |
| A `-tests` | `-session`, poll, poll-events, wake, post-turn-relay, guest-runtime, actor-failure, framework-{actor,job[testkit],value,kernel,trace,async[entrypoint]}, interpreter-runtime[testkit], os-kernel, wasmtime 47.0.3[cranelift], serde_json (all current dev-deps move here) |
| session | + `-failure`, + `-close`; drop dev-deps `wasmtime`, `interpreter-runtime`, `os-kernel`, `trace`; keep `serde_json`, `framework-job[testkit]` only if inline tests remain |

Acyclic order: poll -> `-failure` -> `-close` -> session -> `-tests` (nothing depends on `-tests`).

## 5. Downstream edits (reverse deps of `semio-plugin-host-poll-session`; `P` as above, `W`=`🧰️framework/🛍️products/💻️os/🔨️modules`)

| File | Change |
|---|---|
| `W/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs:10` `use semio_plugin_host_poll_session::{GuestPollSession, GuestPollSessionStatus}` | **none** if session re-exports both (it does); only caller of `event_input`, `drive_step`, `close_step`, `terminal_is_empty` (unchanged signatures) |
| `W/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/Cargo.toml:54` | none (still depends on session only) |
| `W/🌉️mcp/🧪️tests/🌱️process-arena/members.json:53` | add 3 members (`-failure`, `-close`, `-tests`) in the same shape as the existing entry (`role: product`, `explicitContribution:false`) |
| `🧰️framework/Cargo.toml:979` and root `Cargo.toml:426` workspace `members` | add 3 paths |
| `📋️build-owners.json:53` | add 3 `@semio-tech/framework-plugin-host-poll-session-{failure,close,tests}-rs` rows (root/manifest/packages) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json` lines 135, 1049, 1947, 2877 | add `{package, optLevel:"3"}` for `-failure` and `-close` in each of the 4 profile blocks (tests crate not needed unless peers list test crates) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/📥️consumption/🟦️.ts:65` | add the new package names to `packageNames` (the constraints law) |
| Each new dir: `📋️project.json` (`@semio-tech/framework-plugin-host-poll-session-*-rs`, tags `scope:framework`,`language:rust`) | new |
| `semio-plugin-host-poll` (`P/📦️packages/🦀️rust/Cargo.toml`) | no new deps; hosts `GuestPollSessionStatus` |
| Carving list (`🏗️native-build/🎟️admission/🧬️schema/🔣️.json` `unitCeiling.carving`) | **no entry added**: the warden asks to fit, not to list. Only after A+B+C if a unit still exceeds, add `{crate,target:"host",measuredMegabytes,budgetMegabytes,action:"split-tests"}` (precedent: `semio_plugin_tests_06`, 3060 MB) |

No other crate imports `GuestPollSession`/`InputRefusal`/`failure_service` (grep: interpreter `🎟️call`, schema `🎟️actor-input`, procedural `change-widget-input` only match by substring `…Refusal`, unrelated).

## 6. Order of work and expected effect

1. Plan A first (tests out, ~700 lines + wasmtime/cranelift dev-deps out): removes the test-time instantiations and the runtime link, expected to drop the unit well under 4096 MB; remeasure via the warden ledger.
2. Plan B (failure machine, 427 lines, deepest closure nesting, 26-arm matches): lowers the lib and every remaining test-profile peak.
3. Plan C (close slice) only if the remeasured `lib` or `bin` is still above ~3000 MB; D only if still above.
4. After each step: schema/law files move with their tests (`close.*`, `input-refusal.json`, `failure-crossing.json` stays with poll `⚠️failure`), keep the language-agnostic corpus tests green (`close.test.ts`, `receiver.test.ts`).

## 7. Risks

| Risk | Detail / mitigation |
|---|---|
| Cycle B<->session | the failure machine reads and writes private session fields. Use the frame struct (borrows passed down); never import `GuestPollSession` into B/C. `GuestPollSessionStatus` must live below C (poll crate) or C cannot return it. |
| Recently added `InputRefusal{Open,Crossing,Crossed}` | new state machine in flux: `after_start` is called from the Input phase start (main file), `after_resume` from `Resume` inside `failure_service_step`, `settled(fault_sealed)` from close/terminal checks. Keep the enum and `input_refusal` field in `FailureFrame`; main file calls `InputRefusal::after_start` and `settled` through B's pub API. Moving the type must move `input-refusal.json` and test `input_refusal_crosses_the_failure_service_then_settles` together, and `crosses_failure_service(Phase)` must keep matching `Phase::{ReleaseHeader,CloseOutput,Input}`. Re-read the file right before the move: peers are editing these lines now (file lengths changed during this research: 599 vs 586). |
| `unsafe` `ManuallyDrop::drop` in `Drop` and `terminal_is_empty` | must keep running over the same fields in the same order; frames must not drop or move them. |
| Tests using private access | tests use `super::*`; only 5 `fixture_*` accessors were found (cfg(test)). If other private items are used, expose via `testkit` feature, not `pub`. |
| Re-instantiation | a frame generic over `<T,R>` still monomorphizes per receiver; keep B/C generic only where `GuestPoll<T,R>` demands it, and avoid extra `impl FnMut` generics across crate boundaries (use `&mut dyn FnMut` for the receiver callback in C if it shows measurable savings; it is on the cold path). |
| Build-graph churn | 4 profile blocks + 2 workspace lists + owners + arena members must change together, or `repo` graph/lock check fails. Path length: new paths stay < 256 chars (longest ~210 with the `📦️packages/🦀️rust/Cargo.toml` suffix). |
| Clamp on measurement | 4124 vs 4096 is a 0.7 % overrun: the final-link grant history (`history.json`) may learn a peak x1.1; after the carve verify the unit key `...|bin` rather than the lib key. |
