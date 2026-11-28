# 🧪 Design: Plugin Runtime Faults Reproduced Natively in Seconds

Source: wave 1127 worker feedback (`26/11/13/FLEET-…/wave-1127/proposal-review-worker-speedups-3.md`). Workers lost a ~25 min wasm build per runtime guess, panics surfaced only as `wasm trap: unreachable` with calls left in flight, and an activation served a two-day-old module for 4 h.

## What the code does today (mapped 2026-11-28)

| Concern | Today | File |
|---|---|---|
| Guest host imports | `pure` (log, clocks, trace, operation-*) are wit-bindgen imports; on a native target every one is `unreachable!()` | `🔌️plugin/🧬️schema/🦀️.rs`, `📜️pure.wit` |
| Export glue | one macro family implements every `Guest` trait, only under `cfg(wasm32, p2)` | `🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs` |
| Panic | `set_hook(eprintln!("[semio-plugin panic] …"))`, installed only inside `$ensure` (six exports never call it); abort → `unreachable`; the browser sees an untyped rejection and the 500-line console rolls the text away | `⚛️reactor/🏃️runtime/📦️instances/🪪️descriptor/🦀️.rs` |
| Browser host | `createActorHost` (pure + host-async shim) and the jco bridge `createActorApi` | `🌐️browser-bundle/🏗️materialization/🪢️host-shim-source`, `🌉️component-bridge-source` |
| Native wasmtime host | `ActorHostState: pure::Host`, `classify_guest_trap` → `TurnFault::Trapped(String)` | `🖥️host/🎭️guest-runtime/🏠️wasmtime-host-state-and-wit-hosts` |
| Stale modules | the component receipt (`🧾️receipt.json`, `sourceTreeDigest` over every cargo dep-info input) is published, but `activate` only hashes the staged files; `(unchanged)` hides stale modules | `🖨️describe/🏷️component-receipt`, `🧑‍💻dev/♻️activation` |
| Native plugin tests | in-process app laws (`new_app_with_registry`) skip the actor export path, the host clocks and the browser call order | `🧪️testing/🧪️artifact-app-laws` |

## Design

### 1. One export body, two callers (native test layer)
- The macro defines every export body once as a plain function (`__semio_export_bodies`), compiled on every target.
- On `wasm32-wasip2` the generated `Guest` impls call those bodies (unchanged behaviour).
- On native targets the macro generates `__semio_native_guest()`, a `NativeActorGuest` table of the same bodies. A component's own native test binary (the cdylib's unit test, already used by `descriptor_is_fresh`) therefore runs the real plugin code through the exact export functions the browser calls.
- `semio_plugin_abi::pure` is the only way guest code reaches the `pure` imports. On wasm it forwards to the WIT import; on native it forwards to the `NativePureHost` installed by the test layer. Without a host it answers like an unbound bare host (no clock).
- `NativeBrowserHost` is the Rust twin of `createActorHost`: clock binding, turn checkout/return, the `operation-*` admission checks, `actorExecutionClockUs → None`, `nowMs`, the `original-turn.semantic` fault capture and `report-panic`. The twin sits next to the TS shim it mirrors.

### 2. Record a browser probe, replay it natively
- The bridge records every raw export call of the component instance (interface, method, arguments, outcome) and every clock answer the host shim gives, when the page enables recording (`?semio-guest-trace=1` or `window.__semioGuestTrace.enable()`).
- Values use one JSON projection shared by TS and Rust: `u64` → `{"$u64":"…"}`, bytes → `{"$bytes":"<base64>"}`, variants as jco's `{tag,val}`, records as jco's camelCase.
- The trace document is schema-first: `🧬️schema/🔣️guest-trace.json` (`semio.plugin.guest-trace/v1`).
- The native replayer decodes each call into the guest wire types, feeds the recorded clock answers back in order, calls the same export body, and compares the outcome class (ok, refusal, trap). The first divergence or panic ends the replay with a typed fault that names the call index and the event.
- The macro emits a test per component that replays every `*.guest-trace.json` under the component owner's `🧪️tests/🎞️traces/`. A recorded journey becomes a native regression test.

### 3. Panic → typed fault
- `📜️pure.wit`: `record guest-panic { message, file, line, column, export-name, event }` and `report-panic: func(panic: guest-panic)`.
- `semio_plugin_abi::guest_fault`: a per-call context (`enter(export)` at the top of every export body, `note_event(label)` after the poll lifts its event) and a hook that every export installs (`Once`). The hook builds `GuestPanic` from `PanicHookInfo` and the context, calls `pure::report_panic` and keeps the stderr line.
- Hosts turn it into `Fault { code: "plugin.guest-panic", origin: Plugin, params: file/line/column/export/event }`:
  - wasmtime: `ActorHostState` keeps the panic and `TurnFault::Guest(fault)` replaces `Trapped(<backtrace>)`;
  - browser: the shim keeps it, the bridge throws a typed `GuestPanicError` instead of `unreachable`, and the worker posts `guest-fault` at once, which fails every in-flight request of that actor;
  - native replay: the panic unwinds, `catch_unwind` returns the same typed fault.

### 4. Activation refuses stale modules
- The receipt names its inputs. `ComponentReceiptV1` gains `sourceInputs` (repo-relative path + sha256 per file), from which `sourceTreeDigest` is derived.
- `activate` and `prepare` re-hash those files from the live tree and compare. Refusals are typed and bilingual: `activation.stale-module` (digest differs, with the first changed paths), `activation.receipt-missing`, `activation.receipt-module-mismatch` (staged core wasm ≠ `wasmSha256`).

## Tests (language-agnostic + oracle)
- `🧪️tests/🔣️.json` vectors for the trace value projection (TS and Rust decode the same vectors; Ajv validates the schema), for guest-panic → fault, and for the stale-module verdicts (Python `hashlib` recomputes the digests as the oracle).
