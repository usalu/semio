# Scheduler Runner Identity

The old capacity runner had no process identity in its scheduler checkpoint. Its last heartbeat preceded the warden suspension by 65 ms; the scheduler declared it lost 18 ms after the 117,659 ms suspension ended. Without identity, the scheduler cannot validate the pause receipt. The currently loaded scheduler client records identity, but its source was modified after the old runner started, so the exact historical cause of the missing identity cannot be distinguished from an earlier client version or a failed process lookup.

The current client cached an empty process start token forever if the first lookup failed and silently submitted an unprotected runner. On macOS and Linux it now refuses submission when it cannot verify its own identity, and retries lookup on subsequent submissions. A successful identity remains cached. The warden and pause validation remain authoritative.

A neutral JSON fixture exercises managed capacity submission after a failed lookup, an authenticated pause and unpaused expiry. A SQLite expression independently checks the elapsed-time expectation. The new fixture failed before the fix; it and the existing pause suite pass through `repo tools exec --light bun -- test`. The full `repo test-file` route was interrupted while capturing its source snapshot because of host load.
