# Canvas device release blocker

Restored the missing World3d canvas device hook. It registers a WebGL context-loss listener on the actual canvas, prevents default, publishes the existing typed GPU fault, remounts on retry, and removes listeners on replacement, scene removal and unmount.

Focused React/JSDOM test passed through `repo tools exec --light bun -- test`: one test and six assertions cover context loss, retry and stale listener removal. The WFC linker is owned by the release run and was not launched in this repair; its final return code is pending.
