# ahalf40 half-landed changes

## 1. hostBackingPressureMegabytesV1 (fixed)
Cause: warden/🟦️.ts and the backing-model test imported `hostBackingPressureMegabytesV1`; only the Rust twin (`backing_pressure`, `pressureCharge.backingBasisPoints` in `admission_host`) and the Python oracle had landed.
Fix (host-capacity): `📏️decision/🟦️.ts` gets `hostBackingPressureMegabytesV1` (rounded compressed + rounded swap) and `admissionHostV1` uses `pressureCharge.backingBasisPoints` (backing minus that share of total, floored at 0) in place of the tolerated-swap rule when set; the type and `🧬️schema/🔣️.json` gain the optional `backingBasisPoints`.
Tests passed: backing-model, swap-churn, tree, alarm-ownership. victims-and-backpressure and victim-order timed out in the capacity queue (INCOMPLETE, not failed).

## 2. progress / catalog (fixed)
Cause: the real `reportLanguageTextFindingV1` / `fallbackTextV1` arrived in the catalog after main's copies; both existed, so the later duplicate declarations broke the module. Removed main's duplicate block. Progress test: 24 pass; catalog test not rerun.

## 3. sidecar priority (not mine, still half)
`...🌐️remote-execution/🛰️sidecar/🪜️priority/🟦️.ts` still reads `schema.definitions.Classes`, but the Classes were moved out of its schema into `🏃️process/🪜️priority` (new module). This breaks graph 🛂️admission test and blocks promotion. Owner of the priority move must finish (sidecar TS must take classes from the process module, test reads schemaPath for Classes too).
