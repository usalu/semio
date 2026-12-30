# Folder close ownership

A close request can wait for an in-flight folder archive write. During that wait, the original document may close and a replacement may open under the same runtime key and client ID. The worker now remembers the original object and checks its exact identity after the wait before calling the destructive close. The existing per-client check still applies on entry.

A scratch test extracted the actual worker's close function and reproduced the original lost replacement in `20261227T023632459Z-73534-rnpdu4`. After the fix it passed four exact cases in `20261227T023656317Z-77192-pkvxig`, including a caller without an explicit client ID. The actual worker Vitest suite passed the held-write replacement regression in `20261227T023830897Z-93100-08mt7p` and all nine folder-write acknowledgment tests in `20261227T024101715Z-18333-9x8u96`. The latter runs through the normal worker's in-source tests with one Node worker.

This ownership guard does not acknowledge the independent signed guest retirement or settle media custody. Those outcomes use the exact worker receipt described in `📓️export-cancellation-journey.md`.
