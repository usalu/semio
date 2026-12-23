# Open macOS dialogs block sessions (2026-12-22)

**Rule: no `sample`, `lldb`, `vmmap` or Instruments on this Mac.** They ask for the right `system.privilege.taskport.debug`, macOS opens a password dialog, and the command waits until the user answers it.

Proven from the system log and the window list:
- 20:40:11 `taskgated` asks for `system.privilege.taskport.debug`; `SecurityAgent` (pid 56019) opens and is still on screen at 21:50. The request came from the agents' debugging attempts.
- A second dialog (`UserNotificationCenter`, pid 31353, 410x390) is on screen. Its process was active at 20:41:00. Its text is not known.

Observed:
- In the sessions wfc3d (since 20:41:07) and grid3d (at least since 21:28:08) every command that touches files hangs: state S, no CPU. The same commands work in the other sessions.
- The frozen `repo cargo` launchers 32283, 19380 and 50162 all belong to the grid3d session.

Assumption, not proven: the second dialog is a permission prompt for these two sessions, and file access waits for the answer.

## Resolved (22:10)

Both dialogs are gone and every stuck command has ended; the grid3d session works again. The wfc3d turn was ended by a Stop press at 22:08:56. That the commands resumed once the dialogs were closed fits the assumption, but the text of the second dialog was never seen, so the cause stays unproven.
