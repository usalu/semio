# IFC2X3 wall depth candidate

The ticket-only proof admits the retained Wellness wall #270549 and checks private shape, Axis, polyline, Body, solid and profile ownership, positive rectangle and depth, +Z, project SI length unit, void and fill relations, and the selected 12-triangle Body projection. The projector reports its one expected skipped Axis issue. The Axis is separately checked as a nondegenerate two-point planar polyline.

Four focused tests pass: the shared IFC4 STEP scanner identifies the exact `450.` source token and preserves both surrounding source spans; private geometry projects; shared or additional representation is rejected; WebIFC observes 0.45 to 0.60 m height with unchanged neighboring wall bounds. The WebIFC test currently uses an independently specified fixture replacement rather than an owner export.

The ticket-only worker overlay integrates the IFC2X3 staged owner into the shared sparse source splice. The dedicated contract provides `setWallDepth`, `inspectWallDepthAtRevision`, `setWallDepthStagedAtRevision` and `historyWallDepthStaged`. It returns native project scale and removes only the already verified Axis skip from staged replacement scenes. The shared initial-view diagnostics remain untouched. Browser tests exercise the real worker and session, exact 600.0 export, undo, redo, mixed name edits, recovery replay, and cancellation followed by first retry for inspection and staged write. The overlay accepts the R337 source postimage and the same tests pass against the installed R337 edition.

This remains a ticket candidate. Ordinary installation, app UI, mixed material tests, generated-source type checking and broader regression coverage remain outstanding. The proof also needs deeper adversarial coverage for all association paths, malformed unit assignments and geometry.

### Staged owner proof

The IFC2X3 worker owner overlay now shares the existing Name event ledger with sparse wall-depth changes. Staging preserves the revision and prepares a private candidate snapshot. A scene passed back to the caller is isolated from the commit. The tests verify a mixed Name→depth undo sequence, exact authored before/after tokens, no-op, cancellation and stale tokens. Five proof/oracle tests passed with 27 assertions `20261230T161610558Z-51349-juhsat`. The owner tests passed 2 with 18 assertions `20261230T161816221Z-55936-d1z0cj`. Worker message and exact composite export integration remain open. No ordinary source was changed.
