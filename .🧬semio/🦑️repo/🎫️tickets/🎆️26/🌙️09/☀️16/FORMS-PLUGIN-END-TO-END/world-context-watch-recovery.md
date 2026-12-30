# World3d context watch

Prelink 20261227T082854521Z-57201-c9g8bz reported the missing WorldContextWatch export. The real World3d caller uses it to rebuild its lighting generation after a context restoration; the existing watchWorldContext helper already prevents context loss from becoming final, reports loss/restoration, and returns listener cleanup. Added a narrow React binding using the active renderer canvas and useLayoutEffect; the effect cleanup handles replacement and unmount. Signed peer reads remained queued and were canceled, so this binding is founded on the local helper and caller, not claimed as byte-identical peer recovery.

A focused helper lifecycle check passed (20261227T083220307Z-66765-otxpln). The ticket-local mounted JSDOM/React test exercises the actual component across loss, replacement, restoration and unmount; it passed (20261227T083940182Z-83774-uvc294). A full renderer prelink and native build were not run here.
