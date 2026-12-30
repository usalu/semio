# Writer takeover and protected library mutations

The shared handover implementation changed during this task: the current tab protect method acquires a separate retained mutation guard before the document lock, and timeout takeover acquires that guard before attempting to steal the document lock. It reports lock unavailability and preserves errors raised by protected work. I did not overwrite that concurrent production change.

An independent neutral fixture and simulated Web Locks/BroadcastChannel test exercise a silent channel: a protected mutation returns busy without a steal, while an unresponsive editor remains eligible for takeover. The same test distinguishes a pre-callback SecurityError from a SecurityError raised by the work. SQLite independently checks the expected role. The new focused Bun suite passed 3/3 against the live implementation; this is a deterministic lock-manager model, not a real multi-tab browser run.

A combined four-file run passed 14 and failed 3 because the separately owned delete-lock fixture still expected the old complete result where the current API returns done. That owner was notified. Run the new suite with repo tools exec --light bun -- test '<browser-store>/🧪️tests/handover-guard.test.ts', with SEMIO_TICKET_DIR set to this ticket.
