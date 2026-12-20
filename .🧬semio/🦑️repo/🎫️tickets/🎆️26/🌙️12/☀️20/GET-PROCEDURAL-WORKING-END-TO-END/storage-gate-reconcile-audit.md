# Component pass storage reconciliation

Canonical run `20261220T184735554Z-8019-rtkxuw` held cut `9c41bb411460`: its component-pass storage gate requires and calls `reconcile`, while the sealed component-pass caller supplies no such port. The resulting TypeError is an exact caller/provider mismatch.

Current live caller binds `passAvailability.reconcile()` between pass-start checks; the availability owner observes the current mounted image and real container probe. The live gate accepts optional injected reconciliation, but the production caller actually supplies it. Therefore a fresh normal source capture must include the live component-pass caller, gate and `💾️storage-gate/⚖️availability/🟦️.ts`; reusing the broken sealed cut would repeat the fault. No production source changed during this audit.

Focused live test run `20261220T201813400Z-89903-cpvi7f` passed 4/4: bounded corrected availability, physical fallback, source binding, and a newly added absent-port regression proving a genuine shortfall refuses without holding admission. Test file changed: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/availability-reconcile.test.ts`. No component build was run.
