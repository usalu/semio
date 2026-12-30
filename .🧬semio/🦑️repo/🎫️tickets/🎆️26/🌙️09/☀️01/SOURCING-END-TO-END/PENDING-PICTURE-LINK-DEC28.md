# Pending-picture source-link verification

The shared workspace received the missing `ImportProgressV1` and `usePendingPicturesV1` exports during this audit. The current helper uses the shared per-shell pending-picture store, keys ownership by plugin, app, instance and window, binds pictures to the visible document, and retains the store-owned cancellation and late bitmap retirement. Paint2d consumes these exports directly. This audit did not author the concurrent product changes.

The ticket’s `inspect-sourcing-browser-link.ts` completed with 2,449 linked modules and zero problems. The focused existing pending-import Vitest cases passed 3/3: unrelated edits preserve the pending import until transfer settlement; another window does not repaint for transfer or late decode; and all pending actions remain reachable in the originating pane. One unrelated test was filtered out. These are source/jsdom checks, not a browser or native build.
