# 2D grouped layout commands during live solve

Align, distribute, compact and fill previously calculated against only committed placements, although selection and the canvas showed solver-preview copies. They now calculate against the preview-merged visible layout, and guarded placement mutations still compare their changed rows against the authored head. A peer insertion into a solver-only row therefore conflicts instead of being overwritten.

A neutral fixture and dispatch regression cover aligning a solver-only copy, conflicting peer insertion and distribution using the preview. An independent JavaScript calculation matched the fixture's alignment and distribution coordinates. Native crate, mounted UI and live solver tests were not run. Existing pin semantics are unchanged: unpinned copies can move again when the solver retargets, so this does not promise a permanently maintained alignment constraint.
