# Submitted gradient fallback appearance

When the pending-layer compositor cannot accept a gradient (for example a surface or memory budget that prevents a pending composite), Paint2d keeps a fallback preview visible over the original picture until the matching action publishes. Previously, a subsequent change of gradient stops, geometry or brush opacity caused that already-submitted preview to redraw with the new settings, even though its guest command belonged to the old settings. Starting another gesture could also freeze the altered appearance. This was a temporary visual misrepresentation; it did not itself change the committed command.

The held fallback captures the gradient draft, a private copy of its paint-tool settings and stops, and the opacity at submission. Both live fallback redraw and subsequent frozen preview use that snapshot. An in-progress new gradient still uses current settings. Existing action ownership and settlement remain unchanged.

The mounted witness uses the existing neutral old/new color-stop fixture and actual overlay, forces the real fallback admission path, delays the dispatch, changes stops and opacity, and then checks both live fallback redraw and freezing on the next press. The original implementation failed on changed colors (20261228T180739587Z-59913-sktsn4). Both keyboard and pointer witnesses and the existing retry/held tests pass (12/12, 20261228T180836365Z-60716-xwl6n4). Independent Sharp gradient rendering coverage passed in 20261228T175825414Z-48377-rhwji6. This is a mounted canvas-call assertion, not a packed browser pixel test.

Production file: Paint2dHost/✍️editing/🟦️.tsx. Test: Paint2dHost/✍️editing/🧪️tests/🌈️gradient-retry/🟦️.tsx. No build, browser, or frozen bundle change.
