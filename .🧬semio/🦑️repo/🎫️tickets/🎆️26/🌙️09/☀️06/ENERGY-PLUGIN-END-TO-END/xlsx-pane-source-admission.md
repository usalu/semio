# XLSX worksheet pane source admission

The live XLSX base mutation dispatcher mounts `🧊️set-worksheet-pane/🦀️.rs`, but the entire `🧊️set-worksheet-pane` directory is absent. The mutation test also includes its missing `wire-fixture.json`, and the aggregate JSON schema refers to its missing leaf schema. The text codec expects fields `worksheet`, `workbook_view_id`, `revision`, `freeze`, and `restore`.

The worksheet-pin subtree is a different feature: it controls worksheet selection and is not the missing pane mutation. No active claim covered the missing source path at inspection. The live dispatcher, schema, text codec, and mutation tests carry matching 2026-12-28 13:14 UTC modification times; the lower-level revision-bound pane patch and its neutral TSV fixture exist. A dry-run replica restore of the missing Rust source reported zero recorded candidates, so it did not provide the authored implementation.

The leaf was subsequently authored against the published TypeScript and protobuf wire declarations and the existing lower-level pane patch. It validates restoration by replaying the original edit and checking its exact inverse; addresses are reconstructed when inserting or removing a view shifts `sheetData`. The leaf schema and the fixture required by the existing mutation test were added. The independent Ajv oracle `xlsx-pane-wire-oracle.mjs` passed two valid and two invalid cases.

`repo limits` resolved the module path and reported three mutation test-unit size overages: 314249/262144 source bytes, 4720/4000 lines, and 34/32 source files. Native compilation and the existing Rust inverse, redo, and stale-revision tests were not run; runtime behavior remains unverified. No heavyweight build was started.

## Native authority follow-up

The captured release compile diagnosed a missing sibling `🔣️.json` mutation descriptor; the remaining pane diagnostics were cascading `MutationLeaf` trait failures. Added the descriptor in the same form as adjacent leaves, referencing the existing payload schema and protobuf tag 27. The aggregate schema references that payload's exact ID. The pane source and wire fixture were observed to have changed in the shared tree since the earlier investigation and were preserved. The independent Ajv harness was updated for the current two-case fixture and passed two valid and two derived invalid cases. This verifies authority files and wire schema, not Rust compilation or mutation behavior. A schema catalogue command was cancelled while waiting for capacity before Cargo started; the generated catalogue was not verified.
