# EN 1992 Browser Default Mode (2026-12-09)

The authored workspace defaults to its first mode, `sections`. Its desktop layout puts the 3D viewport in a tab stack ordered `checks, diagrams, viewport`; the shared `pane_tabs` explicitly activates the first role, so checks is visible initially. The `members` mode instead presents the viewport as a standalone primary pane and checks as another standalone pane.

The browser route probe waits for a drawn viewport immediately after the first archive acknowledgement, before interacting with mode tabs. The 240-second EN 1992 timeout with shell ready and one archive acknowledgement is consistent with the viewport being inactive, rather than evidence of a geometry failure. The remedy probe makes the same initial viewport assumption. Select the authored Members / Bauteile mode before waiting for a 3D draw, then exercise the picker and check later revisions as before. This is a static conclusion; it does not yet prove that the selected mode draws.

The same scoped replay reported separately that EN 1993 and EN 1994 drew geometry but had `norm` descriptor HTTP 404 faults. No browser process or source was changed during this audit.

## Live validation

The browser fixture and schema now declare `viewportMode: members` for the EN 1992 route and remedy. Both probes click the shell's stable mode button and wait for its pressed state before demanding geometry. On the narrowed signed Structural host, EN 1992 drew 864 vertices at revision 1.

A diagnostic example switch was pending through 35 seconds and applied by 40 seconds, changing the fixture label and geometry revision 1 to 2 with no browser fault; the world status attribute was null. The program action path awaits host effects before starting its separate operation-settle watchdog, so elapsed time alone does not identify a failed watchdog or a specific slow effect. The neutral picker wait is now bounded to 75 seconds, also used for the remedy's archive fixture change; other remedy actions keep their 20-second limit. Receipts, geometry revisions and refusal checks are unchanged.

The maintained replay against port 6054 passed all 8 tests and 78 expectations: EN 1992 route (both locales) 136.9 seconds, EN 1993 27.6 seconds, EN 1994 28.8 seconds and EN 1992 remedy plus undo 88.8 seconds. The diagnostic script is `en1992-pending-diagnostic.ts`; it leaves no generated files.
