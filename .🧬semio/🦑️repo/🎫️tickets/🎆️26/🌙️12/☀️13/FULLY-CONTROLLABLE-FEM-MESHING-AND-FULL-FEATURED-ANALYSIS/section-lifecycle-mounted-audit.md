# Cross-Section Mounted Lifecycle

The existing proof matrix covered member creation/retargeting, material, support, load, mesh, result and window workflows, but no focused section create/edit/delete/undo lifecycle. Both editor manifests declare `addSection`; their Inspector section rows bind `patchSection` for Area and Iy, with Iz and torsion J additionally in 3D.

The new receipt-pinned `fem-section-lifecycle-smoke.ts` passed on stable 6097 and 6098 at `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`. It creates a named section through Command, verifies exact initial properties, edits each independently through Inspector and reselects the same identity after each, then deletes and uses normal Undo to restore that identity and all edited values.

An initial 3D run had created the section (actual actor command contained all five fields and count rose 1→2) but the test searched below the tree viewport. Scrolling the actual section tree window fixed the test locator; the corrected full run passed. No production source changed.
