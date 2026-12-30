# Library progress after scrolling

The Library put its Working status and Cancel button at the top of the scrolling document list. In a managed Chromium fixture with the actual DocumentLibrary and authored stylesheet, a 320×480 touch viewport scrolled to row 29 of 30 and started Duplicate; the list was at scrollTop 2,974 and Cancel was at y = −2,824 px. The control and progress were outside the visible viewport while the operation was pending.

The existing live status and cancellation button now sit in a non-scrolling region above the list. The button has a 44 px minimum width for coarse pointers. The neutral fixture exercises the actual component with a controlled pending duplicate, using English keyboard Enter and German touch to cancel. In both, status and Cancel remained visible at the same deep scroll position, Cancel measured at least 44×44 px, the signal aborted and the Library resumed. The same browser test failed before the layout fix and passed afterward; the existing Library component suite passed 17/17.

This is a focused component fixture with a test-double operation, not a native Remodel operation or a release-candidate browser journey. No native build or product deployment was run.
