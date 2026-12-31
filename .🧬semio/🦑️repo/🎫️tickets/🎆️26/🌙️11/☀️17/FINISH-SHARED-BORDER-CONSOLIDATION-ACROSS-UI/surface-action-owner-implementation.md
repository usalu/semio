# Surface action ownership

Graph evaluation and World3d cancel pointer hits now resolve their mounted window to exactly one live session with a matching controller. They send both surface and window IDs and dispatch with the session's plugin/instance identity. A missing, retired, ambiguous, or controller-mismatched window is ignored. The World3d producer's cancel arguments remain intact except for the authoritative surface and window IDs.

The shared ownership corpus covers primary, spawned, ambiguous, retired, retargeted, and disabled-space cases. Its SQLite oracle passed all six cases with matching and mismatched controllers through the Node SQLite binding. The portable Bun suite and repo exec calls remained pending without output; blocker g1-m21-780 records the scheduling issue. Native tests were added for owner selection and a World3d pointer hit, including retirement; the shared native build lane must execute them. The graph hit itself still needs an end-to-end native fixture that installs a graph evaluation in the engine surface cache.

## Keyboard and immediate dock retirement

Graph annotation and evaluation shortcuts now resolve the graph's exact session before processing the key, attach its window ID, and dispatch with the session identity. An invalid or ambiguous active graph consumes the key without dispatching. Shift-Escape previously carried only surfaceId; the window-scoping helper now adds windowId for both shortcut kinds.

The session's published window roster can lag the committed dock until synchronization. Overlay hits and graph keys therefore also check the live dock/panel roster, preventing a closed window's retained surface from accepting input in that interval. The native World3d hit regression removes the dock window while leaving the session roster intact. The portable surface-actions fixture covers five roster combinations for both graph keyboard routes and both overlay routes. Node's SQLite binding independently passed all five cases. The repo test-file request remains queued; no additional native build was started.
