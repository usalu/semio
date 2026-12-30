# R125 rectangular beam staged preview

The existing beam preview publishes a mesh with collapsed corners when its width is 1e-20 or a parent-local duplicate offset is 1e20. Both cases were reproduced from the genuine authored IFC4x3 beam using the actual extraction and history path, including a 30-degree rotated and elevated storey. The existing column predicate accepts the normal 90-degree and 30-degree previews and rejects the collapsed meshes. See ifc-beam-preview-collapse.test.ts and ifc-beam-preview-collapse.json.

The ticket-only R125 overlay uses that same predicate for admitted rectangular beam dimension edits and private beam duplication, before history publication. It retains the column check and does not add a predicate to generic walls or nonrectangular geometry. It has dedicated English and German refusal messages. Existing undo/redo uses the original history route; a refused candidate leaves history and bytes unchanged.

Candidate: 🗑️generated/ifc-r125-candidate; immutable eight-file standard manifest SHA-256 f6f4c9e979e42ee9550445c00a87f812c274f0b099ed1971a3e2df15b6b00a17, 6320393 bytes. R119-to-R125 plan: 🗑️generated/ifc-r125-source/plan.json SHA-256 2a52e9de28e5268251a0b56b8a0a93288d13bcc86e332299501880915756901a. R124-to-R125 two-file plan: 🗑️generated/ifc-r125-after-r124/plan.json SHA-256 ea3e83e36b2c13081b64b4570dcd580c8d1abd02a9b59ff12f6ccb8a4c878d4f. The latter requires the R124 source preimage and does not apply to the currently observed R119 source.

The shadow ifc-beam-finite-preview-shadow.ts requires --finite-column-preview and --finite-beam-preview; its first argument is an output directory, --typecheck, or --export-source followed by a fresh ticket-generated plan directory. It authenticates the R119 source plan, the R121 extrusion plan and the column predicate. The candidate was built with repo tools exec --light bun and the two finite-preview flags.

Focused checks:
- ifc-beam-finite-preview.test.ts: 1 pass, 24 assertions, run 20261228T100319449Z-95300-ixytlt; two rotated inputs, both failure modes, no history and exact unchanged serialization.
- ifc-beam-finite-preview-browser.test.ts: 1 pass, 20 assertions, run 20261228T100408166Z-97251-4hl1ck; exact candidate, both refusal operations in English and German, entity roster, selection, history and original byte export.
- Shadow --typecheck: exit 0, run 20261228T100418953Z-97624-u7pt9w.

Both tests default to 🗑️generated/ifc-beam-authored.ifc and accept IFC_BEAM_PREVIEW_FIXTURE. The browser test requires IFC_POC_TEST_DIR pointing to the candidate. Full regression, independent oracle and release staging belong to the owner; these focused checks are not a complete release gate. No production source or Pages files were modified.

## Installed release

All 71 general regression tests and 693 assertions and all eight focused sections authenticated in `20261228T100908657Z-10862-xkqab9`. Exact core `20261228T100508034Z-99544-ymc61e` rebuilt the artifact byte for byte, passed strict TypeScript and ran independent WebIFC on normal edits and duplication and Chromium refusal checks. The 390 px and axe check passed in `20261228T100618081Z-3342-lbt0a4`. [Independent release audit](ifc-r125-beam-preview-independent-audit.md)

The Pages checkout replaced R124 in `20261228T100913373Z-11050-saxvhz`. Its manifest and all eight installed files matched byte for byte in `20261228T100923402Z-11400-gahdvq`. The R119-to-R125 source plan reverified ordinary preimages in `20261228T100448507Z-98757-1zp4rw` and awaits the managed capture boundary. The release sweep now creates its requested capture directory, and the full R125 run exercised that change.

Stock Firefox 162.0.1 passed the exact installed R125 in `20261228T101058045Z-15370-gza2ig`. It rejected a collapsed column width after a valid resize, preserved the edited STEP download, and still restored the original and accepted edit in one undo and redo. The material relationship, GlobalId fallback, wall opening and slab recess passed in the same run. The beam-specific refusal was verified in Chromium.
