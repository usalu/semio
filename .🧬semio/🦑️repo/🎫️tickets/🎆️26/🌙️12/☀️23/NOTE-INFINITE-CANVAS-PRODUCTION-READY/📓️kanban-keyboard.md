# Keyboard moves in widget previews

December 27, 2026

Kanban columns now move left and right within their horizontal row. Cards continue to move up and down in a column and left and right between columns. The preview sends the same move shape used by pointer drops and caps the requested index at the destination length. A pressable region outside the draggable list receives no move, and Enter or Space on a column group no longer sends an action the Kanban guest rejects.

The existing shared Ink preview JSON fixture adds horizontal moves in both directions, a cross-axis boundary, a regular pressable region, and Enter and Space on a column. AJV validates the preview tree against the shared schema. The mounted React suite observed the incorrect drag membership and missing column move in run 20261227T040757606Z-97846-vrwp59. It separately observed the unsupported group press in 20261227T040936723Z-5551-bq4scu. All 26 focused preview, canvas and math tests passed after the fixes in 20261227T040950280Z-6648-lbneoo.

The release browser journey now checks the persisted board after returning a card to its prior column and after reordering columns via keyboard. The browser journey file passed the Node syntax check. The new browser assertions need the production artifact under qualification.

## Wheel routing in nested previews

Canvas wheel handling now checks the nearest declared scroll boxes and their parents in the requested axis. A wheel over a nested card can scroll its overflowing column or row. Shift-wheel reaches horizontal overflow. A clipped, non-scrolling region leaves the gesture with the canvas, and Ctrl-wheel still zooms the canvas.

The shared Kanban fixture now supplies the axes and expected destinations. The mounted canvas harness dispatches standard cancelable wheel events and verifies both native cancellation and camera transforms. The original handler failed the vertical ancestor case in 20261227T041145958Z-15255-qylm37. The updated suites passed all 27 tests in 20261227T041205723Z-16545-h8oe2f. A real Chromium overflow gesture has not been run on the refreshed release.

The final 27-test rerun in 20261227T041553415Z-36338-xdhj1v checks this behavior with ordered sibling lookup deferred to keyboard input, which avoids scanning each row during rendering.

Run 20261227T041916090Z-57819-iz5x8s ended with all 27 focused tests passing. The Kanban keyboard expectations now observe the complete widgetInput event through the mounted canvas host, including the block identity and action timestamp.

## Pointer ownership during dragging

The shared Kanban fixture now sends motion and release from a second pointer before sending the owning pointer movement. The previous renderer published a card move on the second pointer release in 20261227T043447719Z-44330-kcf645. The drag now ignores foreign pointer motion and release, and ignores later motion after the owner has released. The original drag still publishes one move and clears its preview offset. All 33 focused tests passed in 20261227T043520524Z-50409-rg46eq.

A stricter test also starts the second pointer on the already-held card. It exposed an enclosing column move in 20261227T043611237Z-60486-7rrjvu. The held card now keeps that second start from reaching its enclosing column. The final regression run passed all 33 tests in 20261227T043630644Z-68282-ojfr73.

Interactive draggable regions now declare their Alt-arrow shortcuts for assistive tools. A focused DOM test caught the missing declarations in 20261227T044110625Z-23436-dijtri. Run 20261227T044132457Z-24443-cghlz5 passed all 34 focused tests.
