# Draw nested shadows at the viewport edge

Draw's cached group compositor now includes the reach of descendant effects when it sizes a parent surface and decides whether that surface intersects the viewport. A shadow remains visible when its source artwork is offscreen. Each layer contributes the sum of its nested effect margins, then the compositor takes the union. Hidden layers no longer make an otherwise bounded effect allocate against the full viewport.

The neutral fixtures cover shadows cast into view from both sides and two nested shadows whose offsets combine. The independent Canvas reference draws the expected shadow directly and compares a visible pixel to the Draw compositor. The original implementation returned transparent pixels in both initial cases in `20261230T162411642Z-12720-oo4h7h`. The expanded Canvas2d suite passed 74 tests and 387 assertions in `20261230T162453705Z-24963-v8zy8d`. All 17 mounted startup and image tests passed in `20261230T162453710Z-24962-zr4vkw`.

The repository cleaner completed successfully. It reported no eligible file removals and no cache units reclaimed. At 16:25 UTC both production producers, their staging and acceptance chain, and the native scene test remained live and waiting on host capacity. The Pages manifest still identifies the existing preview.
