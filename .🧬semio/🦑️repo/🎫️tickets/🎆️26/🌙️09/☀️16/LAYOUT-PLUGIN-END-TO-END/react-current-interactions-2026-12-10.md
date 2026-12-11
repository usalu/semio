# Current React Interaction Checks

- Current Canvas2dHost mounted React input-contract suite passed 33/33 under ticket-local Vitest/jsdom with one worker, run 20261210T215838899Z-35141-718x8m. It mounts the actual Canvas2dHost with its session seam, including picking, pointer cancellation/modifiers and catalogue drop; it does not mount the Layout application.
- Actual React catalogue drop hook and camera math passed the isolated simulated-hook test, run 20261210T215942556Z-38761-w0s46x. It checks painted coordinates across an async drag-leave and the terminal ordering.
- Extracted current Layout Rust coordinate resolution, release, tool routing and Drawing window cancellation passed 28 neutral cases, WGPU camera fixture and singular guard in 20261210T215942556Z-38762-sq9s0t. This is a standalone native harness with boundary types, not the integrated Layout actor.
- The ticket Drawing window-guard test initially failed due to an obsolete two-argument matcher; current source uses the three-argument shape call after the guard. Corrected the ticket matcher and it passed in 20261210T220012616Z-39489-x5wtu3. It is a source-bound assertion, not mounted Drawing.
- The independent rendered gesture corner witness passed in 20261210T220030837Z-39836-0gum0k, and the two synthetic painted-pixel oracle tests passed in 20261210T220030837Z-39835-7459p7. These validate the witnesses, not actual Layout rendering.

No actual current-source full Layout app, semantic frame selection/delete, Drawing publication, undo/redo, archive reopen, or signed original Package journey was run. Those remain acceptance gaps.
