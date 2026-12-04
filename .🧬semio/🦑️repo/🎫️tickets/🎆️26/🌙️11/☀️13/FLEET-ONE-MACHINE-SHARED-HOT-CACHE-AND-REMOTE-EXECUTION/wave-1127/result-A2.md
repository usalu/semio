ready to land: /Users/ueli/semio-wave-sp/1203/A2/stage (queued `A2 … U1c,U3`; gate check by the train, `--rebase` merges H445/A1 edits of `🎟️admission/🟦️.ts`)

# A2: compiler memory forecast keyed by canonical rustc invocation identity

Problem (GIS `hub-txt-cancellation-growth-audit.md`): the admission request did not carry the rustc argument shape, the Warden cancellation (5,522 MiB, request 6,903 MiB) was matched by crate-name text and expired after 1 h, and the cold serial fallback / parent-allowance cap could understate it.

What the stage does
- Schema (`🎟️admission/🧬️schema/🔣️.json`): `InvocationV1` (edition, opt-level, lto, codegen-units, debuginfo, linker-plugin-lto, target-cpu, target features, Cargo features), required in `AdmitRequestV1` and `CachedRequestV1`; records `InvocationBoundV1` (warden lower bound) and `InvocationPeakV1` (completed peak) as separate records; `Policy.invocation`; bilingual `Messages.invocation`.
- Identity (`🪪️invocation/🟦️.ts`): package|crate|target|sorted crate types|flags, computed from the argument vector rustc actually receives (Rust wrapper: after bounded response files and serial flags; unit cache: `admitFactsV1`). One and eight codegen units never share it.
- Durable store: one fsynced, renamed file per record in `invocation-bounds/` and `invocation-peaks/` beside `units.jsonl` (no lease needed, crash-safe, restart-safe, newest 8 per identity). A lower bound holds until a newer completed run of the same identity exists (`retainedLowerBoundV1`), with no time expiry.
- Broker (`🎟️admission/🟦️.ts`): the crate-name lookup is replaced; a warden cancel record is attributed to the running unit by its pid/ancestors (build scripts by OUT_DIR) on every waits tick, on a non-zero `done`, on socket loss and on `close`, and stored as a lower bound (max of warden figure and unit peak). The bound (x1.25, `cancelledFactorBasisPoints`) is applied after the exact AND the conservative prediction (the conservative read is bounded by `predictMilliseconds`). The cold serial fallback, the stalled-head serial rescue and the grant cap are bypassed when they would understate the bound (log line en/de, refusal `parent-memory` so growth is asked). Completed runs (exit 0) record peaks; cancellations never train peaks.
- Wiring: `component-pass` and `withArtifactCompilerAdmissionV1` pass `invocations`; the Rust `semio-build-scheduler` sends `invocation`; the unit-cache facts carry it.

Proof (independent oracle `🪪️invocation/🧪️tests/🐍️.py`, corpus `🔣️.json`, closed by `🧬️schema/🔣️.json`)
- Ran in an overlay (`bun test`, nice 10): invocation laws/store 7 pass (flags, identities, retention, forecast = Python oracle; restart; torn/foreign files; window); broker 4 pass (old/new flags same crate; failed prediction + serial bypass; warden cancel -> durable bound -> new broker 3 h later -> newer completed run retires it; peaks); watchdog 10, available/broker 21, deadlines 9, parent 6, artifact 4, key tests 11 pass. Mutation check: removing the serial-bypass guard fails its test.
- Rust: `rustc --test` of the scheduler 19 pass, reading the same corpus (include_str) with a tiny JSON reader.
- Real wire: the compiled Rust wrapper through a real broker (e2e) sent valid requests and one peak per identity (1 and 8 codegen units).
- `tsc -p` over the touched files: no error in touched code (5 pre-existing errors elsewhere: component-pass 588 `SEMIO_OFFLOAD`, headroom, schedule/source, plan).
- Tests rewritten because the removed crate-name path is gone: `🧯️available/🎫️broker` (build-script and crate cancel), `🐕️watchdog` (stall now via the invocation store, stage name `invocation`).
- Not run: `🧪️tests/🟦️.ts` tests that need a Script process invocation (6 fail the same way on live under raw `bun test`); `♻️replay` fleet-tier test fails the same way on live; no `repo land check`, no real Cargo build.
