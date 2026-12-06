# Tree Breaks 2026-12-05

## TS build tool (fixed)
- `host-capacity/🎫️gate/🟦️.ts:302` reads `schema.definitions.LockOwner.pattern`, but `host-capacity/🧬️schema/🔣️.json` had no `LockOwner` definition, so every `repo cargo` failed with a TypeError.
- Fix: added `LockOwner` (string, pattern `^[1-9][0-9]*:[0-9]+:[A-Za-z0-9_-]{8,32}$`, matching the writer `${pid}:${now}:${id}`) before `Grant` in the schema.
- Verified: `repo cargo ... -- --version` now passes the gate (it only fails on Cargo's own first-argument allowlist, which is expected).

## Rust kernel (already fixed by others)
- `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-framework-kernel` finished OK (only warnings).

## PDF17 registered-edit tests closure
- `check --tests -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests` completed with no errors (warnings only; 688 units, 463 compiled).
