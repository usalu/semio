# Signed Original In-Flight Cancellation

The actual signed actor original reader and Store canvas-original worker now have a focused regression for a page in flight at cancellation. The old owner fences a replacement until the real Hub terminal; its late page is suppressed. After replacement, stale page and terminal frames bearing the old request ID do not affect the new owner, which receives its own page. Wire and session state are mocked. No production change was needed for this observed sequence.

All four signed reader integration tests passed in 20261210T225914174Z-46389-fp6os7. The neutral receipt values are in original-close-cases.json beside the test. The independent SQLite state-table oracle passed in 20261210T225914172Z-46390-88t78e. This does not establish real Hub, guest, browser or segmented dispatch behavior end to end.
