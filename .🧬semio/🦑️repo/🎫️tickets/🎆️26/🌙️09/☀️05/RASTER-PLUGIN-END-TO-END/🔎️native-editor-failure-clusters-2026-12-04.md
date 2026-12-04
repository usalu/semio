# Native Editor Failure Clusters, December 4

The 17:26 wake run finished editor companion 88 passed, 26 failed. The command companion retained five failures at receiver start-close with `advance_pending=true`, confirming the resident forward-custody condition; the web runtime owner is repairing its test fixture.

The expanded editor companion has distinct signatures, not all explained by that receiver:

- Four selection command tests require pointer-identical selection spans.
- Flatten and merge command tests exhaust the shared 99,999-turn testkit loop; mounted flatten, merge and mask publication tests separately exhaust settlement with a second completion strong reference and one foreign alias. These are separate observations pending root-cause work.
- Two stroke stream tests receive `interactive-job.worker-continuation` with `raster-store.pixel-close`; a bucket history test remains in replay.
- Archive test cleanup quotes 1,049,216 release bytes against a 1,048,576 per-turn release grant, an exact 640-byte shortfall. Two live-envelope tests drop a populated owner.
- PNG chooser fixture reports missing or over-limit chosen file; incoming-media fixture finds no imported layer. Real browser PNG import succeeded, so these failures do not themselves establish a product regression.
- History census sees no cases under the companion manifest root; its schema resolver separately reports `/target` `OptionLabelMissing` for `mask`. English and German label tests expect add-pixel strings absent from their generated scene.

The log records test outcomes and immediate causes, not complete root causes for each family. No production edits or builds were performed in this audit.
