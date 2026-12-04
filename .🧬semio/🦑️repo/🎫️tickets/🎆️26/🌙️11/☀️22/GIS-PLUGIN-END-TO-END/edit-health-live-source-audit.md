# Edit Health Live Source Audit

The g1-m11 published TypeScript lane exposes 10 diagnostic records: TS2345 three, TS2322 two, TS2339 two, and TS2554, TS2769 and TS2367 one each. The report lists more files than its diagnostic array, so these counts describe the published records only and are not a complete error count.

The production TS2554 remains in live host-capacity/🟦️.ts:226: requestHostRebuildCapacityV1 receives four arguments, whereas its owner host-capacity/🎫️gate/🟦️.ts:196 declares two required arguments and one optional reuse callback. Removing the fourth argument is the shortest type-level repair, but compiler-growth policy may be part of an in-progress API change, so the owner must decide the intended semantics.

All nine published test diagnostic locations still contain the reported expressions in live source. This static comparison does not prove they still fail typechecking because their types and declarations can change independently. Two additional listed non-test files have no diagnostic details in this capped report, so their current state is unknown.

No builds, tests, or production source edits were made.
