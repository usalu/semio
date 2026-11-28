# 🧪 Status: Plugin Runtime Faults Reproduced Natively (2026-11-28 18:10)

Design: `design.md`. Scripts used to stage the patches: `🧰️scripts/`.

## Summary of the four deliverables

| # | Deliverable | State |
|---|---|---|
| 3 | A wasm panic surfaces as a typed fault | **Landed** (`repo land`, rollback `stage-panic-20261128T034052-3d244f`). Proven natively and in the generated browser shim. **Not yet proven** in a rebuilt wasm component under a live browser probe. |
| 4 | Activation refuses stale modules | **Landed** (`repo land`, rollback `stage-sources-20261128T171416-fac7e3`; all gates green including the staging-root suite). Proven by vectors, the Python oracle and the activation laws. **Not yet proven** in a live `activate` (it needs a component rebuilt by the new publisher). |
| 1 | Native test layer under the browser's host interfaces | **Partly done.** The `pure` seam is landed, and the Rust twin of the browser host shim is written (TS side of its vectors 7/0). Still open: compiling the export glue natively, and the macro-generated native guest table. |
| 2 | Record a browser trace, replay it natively | **Not started.** The design is in `design.md` §2. |
| done | Recent browser-only fault reproduced natively in < 30 s | **Not reached.** The candidate is FEM 3D *Playback Pause*: a panic in `shared original alias must retire or transfer` during `resultAnimationTick` (ticket 26/11/25 GET-FEM-3D…, `untested-features-3d.md` F-G). Reproducing it needs pieces 1+2. |

## 3. Typed guest panic: what landed

- **WIT.** `📜️pure.wit` gains `report-fault: func(fault: list<u8>)`. It carries one encoded framework `Fault` with code `plugin.guest-panic` and params `export`, `event`, `file`, `line` and `column`. The schema is `🧬️schema/🩹️guest-fault/🔣️.json` (`GuestPanicFaultV1`, an `allOf` over the diagnostic `Fault` schema).
- **Guest.** `semio_plugin_abi::guest_fault` (`🧬️schema/🩹️guest-fault/🦀️.rs`):
  - every one of the 70 actor-world exports opens with `guest_fault::enter("<iface>.<fn>")` (macro `📣️macros/⚛️wp4-reactor`, patch script `🧰️scripts/enter-guest-calls.py`);
  - `poll_wit` notes the WIT event it lifted (`event_label`, exhaustive over the 26 `events.event` cases);
  - the hook is installed by every export, not only by `$ensure`. It keeps the `[semio-plugin panic]` stderr line, then calls `pure.report-fault`.
- **`pure` seam.** `semio_plugin_abi::pure` (`🧬️schema/🎛️pure/🦀️.rs`) is now the only way guest code reaches the `pure` imports. On wasm it calls the WIT import. On native it calls the `NativePureHost` a test host installs, so the imports are no longer `unreachable!()` on a native target.
- **Hosts.**
  - **wasmtime:** `report-fault` is a trappable import. The trap carries `GuestFaultTrap` (guest contract), and `classify_guest_trap` returns `TurnFault::Guest(fault)` instead of `Trapped(<backtrace>)`. This covers the actor host, the async host, the manual operation linker and the describe test host.
  - **Interpreter:** records the fault into the guest diagnostics.
  - **Browser:**
    - the generated shim's `reportFault` throws a typed `Error` with `.fault` and keeps it;
    - the bridge refuses every later call of that activation with the same error at once, so nothing is left in flight;
    - the worker's `worker-fault` carries `fault`;
    - `formatShardWorkerFault` prints `{plugin.guest-panic}`;
    - `onActorTrap(actorId, message, fault?)` hands the typed record to the shell.
- **Evidence.**
  - Native `cargo test -p semio-plugin-abi guest_fault`: 2/2.
    - `every_vector_fault_is_what_the_guest_encodes`;
    - `a_native_panic_inside_an_export_reaches_the_host_as_its_typed_fault`: a real `panic!` inside `enter("reactor.poll")` + `note_event("timer")` reaches the installed host with code, export, event, file and line.
  - All host crates (guest-runtime, imports, operation, wit, interpreter, shard) compile natively.
  - TS:
    - `🩹️guest-fault/🧪️tests/🟦️.ts` 6/0: Ajv over the diagnostic `Fault` schema, and the generated shim throws and keeps the fault;
    - `🪢️host-shim-source/🧪️tests/🟦️.ts` 7/0.
- **Not verified.**
  - The wasmtime law `🔬️guest-fault-trap` landed, but the guest-laws crate does not compile right now. A peer re-mounted `🔬️wasmtime-runtime` at 15:58, and it imports a `RELAY_JOB_BUDGET` that is not exported.
  - No wasm32 build of a component with the new import yet, and no browser probe of a deliberate panic. The wasm-only export glue (`🎭️exports`, macro bodies) was reviewed but not compiled.

## 4. Stale-module refusal (landed)

- **New member `🖨️describe/🏷️component-receipt/🌳️sources/`.**
  - Schema `ComponentSourcesV1`, the verdict and bilingual texts.
  - `🟦️.ts`: canonical encode/parse, `componentSourceVerdictV1` and `readComponentSourceVerdictV1`.
  - Vectors plus a Python `hashlib` oracle plus Ajv: 11/0 (landed as new files; nothing imports them yet).
- **Landed edits** (the fixture `🧫️fixtures/🔌️staging-root.json` gained the `📥️entry` source it was missing).
  - Component pass: `ComponentProvenanceV1.sources`.
  - Driver stages: hand the rows to the browser stage.
  - Publication: writes `🧾️sources.json` beside `🧾️receipt.json`, bound to `sourceTreeDigest`.
  - `stagedComponentFacts`: re-hashes the rows against the live tree.
  - `preparedComponentVerdict`: new kinds `stale` and `unattested`, so a stale host module refuses activation.
  - `staging-root` test: new cases; its `whatwg-url` import is typed via `createRequire`.
- **Effect once landed:** every module published before the change has no `🧾️sources.json`, so it is `unattested` until rebuilt. That is intended: the 4 h stale-serve case.

## Also done on the way

- `🌉️call/🧪️tests/🟦️.ts` was stale on live: it grepped `🌉️call/🦀️.rs` for code that had moved into sub-files, and three strings exist nowhere anymore. It now reads the member's whole Rust tree, and the three assertions on vanished code are dropped. It is green, and it had been blocking every landing in that member.

## Next steps (in order)

1. Rebuild one plugin through the component driver, check that `🧾️sources.json` is published, `activate` it, edit one framework source, and expect `[excluded] … stale`.
2. Build one small component (`🖥️host/🧪️testing/🧩️component`) for `wasm32-wasip2`, add a deliberate panic action, and probe it in the browser. Expect a `plugin.guest-panic` worker-fault at once.
3. Native layer:
   - mount `🎟️context/🌉️call/🎭️exports` on every target, gating only the `*_owned` exports that use `core::arch::wasm32`;
   - ungate `🚪️io/🛂️authority` (it now only needs the `pure` seam);
   - add a macro-generated native guest table;
   - mount `🪢️host-shim-source/🦀️.rs` (`NativeBrowserHost`) in the facade crate and run its vector test.
4. Trace recording in the bridge (wrap the raw instance exports and the shim's clock answers), `guest-trace/v1` schema, native replay test emitted by `plugin_exports!`. Then record FEM 3D Pause and replay it.
