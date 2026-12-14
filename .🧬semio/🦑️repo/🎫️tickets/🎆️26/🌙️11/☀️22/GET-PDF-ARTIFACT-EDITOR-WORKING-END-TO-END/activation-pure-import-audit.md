# Activation Import Audit

Activation run `20261213T000620661Z-99433-3vtwse` was admitted for 1728 MB and then exited 1 before the journey because `graph/📥️load/🧩️owner-halves/🟦️.ts` is missing.

`acceptance-cut.ts` imports the pure descriptor combiner through the heavy merge entry. That entry already re-exports the identical function from `merge/🧩️core/🟦️.ts`, which can be imported directly without changing descriptor verification. It also imports the heavy `componentStageTargetV1` only for four source identity fields. That wrapper calls `parseComponentSourceOwnerV1` and adds three unused path fields, so using the original parser with the same absolute manifest and root preserves the identity checks.

A read-only traversal of static relative imports found no remaining route to graph loading after excluding both heavy entries (1,722 files visited). Runtime-computed dynamic imports were not proven by this traversal; a smoke check remains necessary. The verified PDF model, receipts, descriptors, and artifact comparisons remain required.

The verifier now imports the exact pure merge implementation and invokes the underlying source-owner parser with the same resolved manifest/root as the former wrapper. The inventory and emitter contract import the same JSON schema objects directly; catalog-view imports the exact same runtime closure implementation directly. These changes avoid unrelated eager build/storage imports without dropping validations. A real `repo` import smoke passed. The separate full 1728 MB official-product verifier was cancelled while still queued at the request of the parent to avoid competing with real activation; it did not read the proof.
