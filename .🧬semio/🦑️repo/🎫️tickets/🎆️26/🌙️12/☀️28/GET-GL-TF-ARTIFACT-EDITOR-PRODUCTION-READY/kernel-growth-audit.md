# Kernel unit grant-growth audit

Read-only inspection, 2026-12-29; no build, cancellation, grant change or policy change was made. The active descriptor log reports `semio_framework_kernel` needs 1,557 MiB against a 768 MiB grant and requests 789 MiB for at most 15 minutes. Its source-cut Cargo manifest declares a library target.

The captured source’s `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts:1091–1099,1203–1215,1240–1244` maps a real growth timeout to `parent-memory` with `timedOut: true`; for a non-final native or WASM unit on the local pass, it then clears that refusal, marks the unit serial and caps its broker scheduling estimate to the parent allowance. The logged general growth path itself requires the pass not be fleet-only. `strictNativeLinkV1` is a primary native bin that links and `strictWasmLinkV1` is a primary WASM cdylib that links (lines 488–500); the named kernel library is not such a final. Thus a normal timeout for this unit leads to the existing solo admission path, not an immediate fatal refusal. Cancellation, authentication, host infeasibility or a different unit may take different branches.

Serial scheduling is not immediate admission: `availableFor` and `availableAdmissionV1` continue the host warden, swap and physical constraints (lines 801–811). The process may wait after timeout and may still fail for independent compilation or admission reasons. Keep the existing retry running.

For a later retry, the existing explicit command-grant interface can request a retained 2,048 MiB parent reservation through the normal queue:

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2048 -- repo ./📜️script.ts dev browser-describe stdio-mesh stdio
```

`🌡️host-capacity/⌨️command/🟦️.ts:103–124,146–157` constructs the retained request and launches the child only after admission. `🌡️host-capacity/🟦️.ts:171–179` reuses a live inherited retained reservation that covers the root request. This example exceeds the observed unit estimate, but driver overhead and later units can still require growth; it may wait longer in the host queue. The descriptor route under this wrapper has not been run as part of this audit. It cannot change the active grant, and restarting cannot guarantee the same source cut, product lane or all unit hits. The shared cache can reuse eligible retained units, as independently observed in `descriptor-cache-events-audit.md`.
