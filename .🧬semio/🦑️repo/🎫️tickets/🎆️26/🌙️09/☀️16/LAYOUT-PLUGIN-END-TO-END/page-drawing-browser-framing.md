# Page Drawing Browser Framing Acceptance

The React browser journey now deliberately changes the host camera, waits for it to settle, applies Zoom to Page, and waits for a distinct settled framing. A pixel witness requires both live preview and committed rectangle to reach the actual pointer corners, so an offset or scale error cannot pass merely by changing pixels elsewhere. Exported geometry is polled until commit, undo and redo settle.

`node --check` passes for the driver. The independent sharp raster fixture passes for the correct rectangle and rejects both shifted and scaled counterexamples. The real browser journey has not been run; these checks do not establish mounted behavior.
