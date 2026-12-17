# 🤝 Handoff (2026-12-15, evening)

The goal is still open. The PDF editor is not served yet, and the en/de journey, oracle and ordered-map check have not run.

## State
- **The PDF component check has not yet run past the repo CLI.** The installed `repo` binary is stale. It panics at `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:96` on a refusal reason it has no text for. Every `repo cargo` fails until a fresh `repo run repo-mcp:install` succeeds.
- **The last install (`🗑️generated/r0115/install4.log`, run 20261215T181557121Z-24912-9jevk3) finished with exit 0.** The fresh binary includes fixes 2–4 below. The PDF check after it was stopped before it ran.

## Fixes made today (all unverified until the reinstall plus check pass)
1. `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs`: re-export `OriginalMediaWireCommit`. It fixes `semio-framework-kernel-json` E0425.
2. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`: an unknown refusal reason now falls back to `unrecorded_refusal` instead of panicking. It still panics under test.
3. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🏃️invocation/🟦️.ts`: the stale import of the moved `🧹️disk-watermark` module now points to `../../🌡️host-capacity/🧹️disk-watermark/🟦️.ts`. That stale import had blocked every repo install with ENOENT.
4. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/📈️change-rate/🦀️.rs`: import the `Q` trait. It fixes the repo-cli E0599 `no method g`.
5. Poisoned unit-peak telemetry. The purge is described in `pdf-crate-split-1215.md`; the broker fix is in `unit-peak-telemetry-fix-1215.md`. Open items there:
   - two `🧊️cold-class` failures;
   - a typecheck re-run is pending;
   - `admissionReserveBytesV1` is not imported in `🧩️component-pass/🟦️.ts`, from another agent.
6. A deadlocked orphan `run-many` was killed (`run-many-lease-self-deadlock-1215.md`). git fsmonitor was stopped to free memory.

## Next steps
1. The install is done. Reinstall only if `repo` reports a stale contract again. It takes more than 40 min; do not cap it below about 3 h.
2. `repo cargo --configuration=prototype --store=shared -- check -p semio-hub-stdio-pdf-component --lib --message-format short`. "NOT RUN (capacity…)" means memory, not code. Retry it.
3. Launch playground #36, then run the three checks from `verification-readiness-1215.md`. Use the printed origin for `PDF_PANE_URL`, not 6260.
4. Update `pdf-round-1214-status.md`, delete `🗑️generated`, and close the ticket.

## Memory
The host is 16 GB with a 3276 MB floor. The Claude app and the fleet replica take about 6 GB. Expect waits.
