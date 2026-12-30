# Renderer panel and fresh-history revision contracts

- Spawned window faults are retained as a window-ID keyed record and selected for the window body. The mode windows receive the shell-owned live active-tool ref.
- Fresh history captures the exact source attachment and revision before exporting, checks it after export, after reading references, and after keeping the provisional copy. A stale provisional copy is removed and purged. Failure while writing a provisional copy also rolls it back. The active document identity is checked independently of the host object, which is rebound each render.
- Focused Vitest coverage includes source retirement before copying and opening, provisional cleanup, and a change during export. Mounted real-owner coverage remains outstanding.
- Repository test-file timed out after 300 seconds without results; local typecheck remains pending. Blocker g1-m06-341 records the delay.
