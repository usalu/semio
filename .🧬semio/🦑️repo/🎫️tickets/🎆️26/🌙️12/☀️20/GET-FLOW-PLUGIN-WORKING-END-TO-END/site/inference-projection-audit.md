# Inference failure projection custody

`OriginalCauseLoan` dispatches `Fault.domain` and inference `Execution` through `FieldProjectionSource`. A fault domain is `Box<DslValue>`: the existing DSL blanket implementation quotes two units plus path length. `ArtifactInferenceExecutionError` previously supplied only unfunded view and key methods, so even the null-cause test failed on the funded route. Its five fixed fields and four progress fields now quote one unit; a non-null `OriginalTurnFailure` remains explicitly unsupported because its projection has no funded seam.

`DomainPayload<T>` now forwards the unexpanded original funded quotes and views, charging one routing unit. It refuses expanded payloads; a child returning pending after performing Work is an invariant failure. These changes do not prove funded projection for arbitrary original causes.

The added Rust test checks fixed quotes and fail-closed nested causes; the existing all-causes receipt test checks output for the null-cause execution branch. Neither was compiled or executed here. The language-neutral `inference-projection-receipt.json` was checked using SQLite in run `20261228T160600389Z-67497-se3j2c`; this confirms receipt structure only, not Rust behavior.
