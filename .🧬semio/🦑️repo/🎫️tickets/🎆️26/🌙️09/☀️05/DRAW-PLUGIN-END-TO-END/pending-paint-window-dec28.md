# Pending image presentation in renderer windows

The closure linked to a deleted export even though the document-scoped paint overlay already had an authored owner. The paint host now passes the current document identifier to that owner. The window now lends the existing shell, program, instance and window identity to its hosted surface. The shared window progress strip continues to own the cancellation control. The hosted overlay uses that progress owner and renders the picture at document coordinates.

Three focused Vitest cases passed. They cover keeping a preview through unrelated edits, hiding it on a different document or window, preventing a sibling repaint after cancellation, and preserving one progress strip when the real window wrapper and the painter are mounted together. Cancellation releases the decoded image and removes the overlay. The fixed path leaves no persistent document asset.

The direct Draw distribution linkage reached 2,432 modules and no longer reported the stale paint import or the held-release registration. That run detected a new, separate preview-peer owner missing from the shared renderer.

All five tests in the pending-import suite subsequently passed, including the Chromium check that an overflowing pane keeps all cancel buttons reachable. Its existing jsdom-only cache test printed canvas-context diagnostics because it does not install a canvas implementation. The actual preview tests provide their own canvas double.
