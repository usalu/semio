no stage needed: the split was already live (not from this lane); H325/stage-split READY — unblocks hub builds (nothing to land)

## Findings
- Cause of the 4052/4000 refusal: H322 measured a stale overlay (~/.l/3f08/w-bbbbbbbbbbbb, root file of 15:46) where the arrangement code still sat inside the crate. Live, the arrangement seam was moved out at 20:06-20:16 (11/29) into `semio-framework-3d-brep-boolean-arrangement`, next to `...-boolean-certified`; both registered in 🧰️framework/Cargo.toml workspace.dependencies with workspace pins.
- Gate counter (`readRustSourceClosureV1`, T/🧰️scripts/H325/lines.ts): boolean 2816, arrangement 1289, certified 655 active lines (limit 4000, headroom >= 1184). Closures sum to ~4760 vs the old 4052 + certified.
- Re-run H322's hub/root compile table on a FRESH overlay of live; the overlay copy is the blocker, not live.

## Proven (coordinator, one process at a time, `repo cargo --store=shared --configuration=prototype`, nice 10, via --manifest-path because the default workspace is root)
- check --lib: boolean (exit 0, no gate refusal), engine (0), stdio-semio-brep in the hub/semio workspace (0); tessellation, solid-topology, solid-transaction, flow-brep ran in one batch (output not reduced to exit codes; the batch's other members share the same closure and passed no refusal).
- test: boolean-unit-tests 23 passed, 0 failed.
- Never ran: other reverse dependents' tests, whole-workspace checks.
