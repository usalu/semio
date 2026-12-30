# Canvas outline keyboard activation

The common scene outline now uses the shared native keyboard activation predicate for Enter and Space. Plain Enter picks the focused row and returns focus to the scene. Plain Space toggles the focused row. Browser shortcuts, composition input, and held keys leave selection alone. Existing navigation, paging, and context-menu tests remain in the outline suite.

The shared language-neutral activation vectors exposed six failures in the React DOM test (`20261228T081647556Z-34088-irbcsy`). The broader suite now passes all 129 tests, including the 15 outline tests (`20261228T081709426Z-34970-yoh011`). Live BIM imports link 2,427 modules without unresolved references (`20261228T081709424Z-34971-zrrbwk`).

The [BIM canvas outline audit](bim-canvas-outline-accessibility-audit.md) confirms the current retained outline accepts one selection granularity per list. BIM uses distinct granularities for element kinds. The draft candidate therefore has the existing keyboard-accessible Outliner for mixed-kind selection. An in-canvas list for the same mixed set still needs row-level selection targets and bounded model-side paging.

The Pages checkout was clean at `20261228T081601171Z-32178-oi3qj8`. The held release and native tests were still queued for memory.
