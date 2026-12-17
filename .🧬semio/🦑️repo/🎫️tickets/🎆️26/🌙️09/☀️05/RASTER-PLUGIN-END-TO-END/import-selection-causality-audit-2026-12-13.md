# Import Selection Causality Audit

The explicit importPngFile work calls RasterImportJob::take_layer_emit. Background structured-media import and clipboard paste call complete_layer_emit instead; their selection behavior must remain independent. Current emissions have empty effects.

The add-layer handler's select_layer_effect constructs an interactionSelect DispatchAction. The retained typed publication path extracts those effects and folds them only after artifact publication (plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs). The fold uses mounted.meta and applies to the local interaction store, but it does not carry a selection revision witness. In plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs:379–437 the fold passes no permit, refreshes the current state and applies replace unconditionally. Its documented permit validates a document revision for host-dispatched interaction, not the initiating selection. A selection made during a long import would therefore be overwritten by a naïve effect.

The effect constructor allocates strings, JSON and a nested DslValue. take_layer_emit currently admits only the fixed-size transfer and zero capacity, so adding that constructor inside its closure would also violate retained allocation accounting. A correct fix needs an explicitly funded retained effect constructor and a framework publication-time condition that compares a captured initiating selection generation in the appropriate session/window against the live generation, before applying the selection. Comparing only the selected IDs cannot detect selection away and back. The producer's captured interaction snapshot alone cannot perform this comparison at publication time. No production change was made.

## Actual public baseline

Headed 6186 run `20261213T162454049Z-51385-08cpyb` decoded and exported the chooser PNG exactly, then timed out waiting for the new Artifact tree row to be selected. The test identified the exact imported row and made no explicit selection gesture. This is the red baseline for a scoped native activation change.
