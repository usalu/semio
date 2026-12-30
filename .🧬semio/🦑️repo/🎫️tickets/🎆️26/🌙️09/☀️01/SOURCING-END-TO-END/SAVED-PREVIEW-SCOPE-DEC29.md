# Shell-scoped saved preview handoff and capture

The active React closure had a stale import of the removed global Last Picture camera handoff. The mounted regression also showed a previous document’s picture remaining visible when a second document started loading. The renderer now matches picture and live viewport by the exact document, window, surface, controller, and nearest mounted shell. It hands off a navigated camera to a drawn matching viewport once, rechecks the document before a delayed replacement, and retains the current already-drawn shortcut within that same scope. The progress panel and its keyboard navigation are preserved.

The saved-picture writer now measures the canvas and drawn windows from the writing shell, filtering nested shells that reuse document identity. A dedicated mounted fixture built two neighboring shell trees, with a nested canvas first in DOM order. The fixed keeper published a gzip record containing only the expected local window and canvas geometry; the independent Node decoder checked the stored bytes.

The recovered mounted Vitest suite passed all 17 tests. Before the keeper change, the linker passed 2,497 resolved modules with zero missing imports following the handoff change. A release-site browser run remains pending.
