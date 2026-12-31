# Mode changes preserve app tools

The primary and spawned mode controls retain each program's tool register when the destination mode omits that tool. The primary session view state reads the register when its queued mode update is applied, so a newer tool choice is not overwritten by an earlier mode click. An explicit empty register stays empty. The old mode-filter helper and its conflicting test corpus were removed.

The mounted React hook tests cover primary, focused spawned, and background spawned programs, a mode change by the keyboard, and a delayed primary state update. The hidden, offered, and explicitly cleared tool cases are declared in a portable JSON fixture and checked with Ajv. The pre-change run reproduced the loss for a hidden tool and a stale choice in a queued update. Five focused cases and all 63 cases in the spawned-program session suite passed. The two changed TypeScript sources passed the repository compiler check. The suite's contribution installation source check was updated to the live hosted receiver route, which retains the receiver under its lease.

The WGPU navbar and instance mode implementations preserve the app tool. Its keyboard step currently reads the primary app session even when a spawned app owns the active window. That separate route was handed to the coordinating agent.
