# Draw canvas gesture teardown

WasmCanvas now aborts a held gesture after removing event listeners and before detaching its session. The existing abort path invokes pointerInterrupted (or pointerCancel as fallback), releases capture, and clears the local pressed state. A session without a held pointer receives no interruption.

The mounted gesture-abort.test.tsx regression moved a mouse pointer before replacing its factory, observed one interruption before detach, and confirmed a subsequent pointerup did not reach the old session. The replacement session unmounted without interruption. The focused Vitest run failed before the change with only detach observed, then passed all three tests after it.

This validates the canvas-to-session teardown boundary; it does not prove that the queued final sample is published after the exact window owner retires.

The session regression holds the down dispatch in flight, queues two pencil moves, interrupts and detaches, and observes the held promise settle. When the down settles, the lane sends both samples and then one release at the final position. The lane drains. All four Bun-native interruption tests pass. No lower-layer change was necessary: detachGpu clears rendering resources but does not touch the lane; end queues the release and resolves held, and the promise continuation pumps the queue.

The session dispatch captures the factory's dispatch closure, which builds its action from the captured controller/surface and onAction; it reads the allowed action set through a current ref at send time. This test substitutes a live dispatcher and does not establish that the exact shell window owner remains current or accepts queued calls after retirement. Shell program dispatch can refuse a retired instance. A full owner-retirement integration test is still needed before claiming publication.

React Strict Mode's idle effect replay and unmount detached both sessions once and interrupted neither. The focused renderer tests and adjacent pointer-identity test passed: 5 tests in 2 files.

A resize between last move and system interruption previously remapped the saved screen coordinates using the new viewport when finishing the gesture: in the focused regression, world (10,10) became (-40,-40). The session now passes the captured immutable sample into its finish path. A real pointer-up still samples its new position with the current viewport. The six interruption tests pass after the change; the regression failed before it.

Draw currently ignores the host's worldX/worldY and worldSamples: its pointer-up and pointer-move commands recompute world coordinates using the dispatched width, height and session viewport. The neutral host fix therefore alone does not establish correct Draw geometry after a resize. Buffered moves also obtain width/height at lane send time, rather than at sample capture. This requires a Draw contract/consumer follow-up and a test at that boundary.

The later capture-viewport fix addresses Draw's existing wire: each session sample retains its viewport dimensions; the lane splits a queued batch only at viewport changes, dispatches groups serially, and keeps pressure arrays paired. The interrupted release carries the sampled dimensions; an ordinary release takes current dimensions. The stable-size case reuses the incoming batch. Draw's existing handlers derive world coordinates from these dimensions, so this covers resize with a stable Draw viewport camera. Independent camera changes during an outstanding gesture remain unproven. Focused interruption and pointer-lane tests passed 15/15 after red resize regressions. Managed typecheck was cancelled after it remained pending over 50 seconds; no typecheck result is claimed.
