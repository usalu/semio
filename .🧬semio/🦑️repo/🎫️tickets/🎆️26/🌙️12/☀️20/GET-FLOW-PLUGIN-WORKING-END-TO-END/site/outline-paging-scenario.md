# Outline keyboard paging scenario

Given a graph with 51 connections, a keyboard user reaches the localized paging controls with Tab, sees the focused controls, activates Next and Previous, and receives the new range. Focus remains on the activated control at either boundary, where another activation does not change the page. The connection list exposes the current page and preserves screen-reader access.

## Verification and limitations

The pager is sequentially focusable, retains its mounted buttons with aria-disabled at page boundaries, labels each pager from the existing localized list name, announces the page range politely, and reveals the otherwise screen-reader-only outline while it contains focus. The existing Testing Library user-event regression exercises Tab, Enter, both boundaries, and the 51-connection range; its locator uses Testing Library roles and names.

Focused Vitest run `20261227T080201372Z-60339-5epogi` did not reach test execution: the host memory warden killed startup at 4962 MB (exit 137) during active builds. Bun TSX parsing of the implementation and test succeeded (`20261227T080500251Z-67777-4n7e2q`). Actual browser focus visibility, generated Tailwind styles, screen-reader announcements, and the test remain unverified and require a subsequent focused run under sufficient capacity. No production build was started.
