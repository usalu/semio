# Find continuation ownership and font reuse

28 December 02:03 UTC

The page index now admits one continuation for each incomplete Find scan. It records a unique search epoch and the next step number. The dedicated hidden `continue-find` view command carries the decimal cursor and can advance only the still-pending step of the known search. The source must still match the app instance, document, full canonical base, layer visibility and page layout. An old cursor from another search and a duplicate cursor from the same search have no effects. Manual navigation can advance the indexed frontier without changing the pending cursor. Completing a scan retires its continuation.

The reader and editor share the same continuation projection. A successful slice updates the controls and updates the canvas only when a visible page gained a match. It publishes no redundant transient mutation. A refused cursor dirties no windows and cannot rebuild or evict the current index. The editor, reader and PDF 1.4 rosters declare the same internal command, which is hidden from the action palette.

Every page decoded during one search step now uses the same snapshot-owned font measurements. Navigation that advances multiple pages one at a time also shares those measurements. The per-page path formerly recreated the measurements and per-name codec cache. Four neutral font fixtures agreed with SQLite on the distinct resource counts. Eleven neutral cursor fixtures agreed with SQLite for ordered and duplicate steps, A → B → A, mismatched source, manual navigation, completion and malformed input. The exact Rust cursor and maximum integer test typechecked with the pinned compiler. Its nine changed modules parsed. Actual native package and mounted browser tests remain pending.

The 02:01 exact focused suite passed 498 of 498 checks before the final reader partial-output consolidation. Cold render after a committed revision change still uses the existing full-search fallback when no scan is present. Previous/next can still synchronously fetch an index that has not been reached. Neither remaining path is covered by the new continuation ownership.
