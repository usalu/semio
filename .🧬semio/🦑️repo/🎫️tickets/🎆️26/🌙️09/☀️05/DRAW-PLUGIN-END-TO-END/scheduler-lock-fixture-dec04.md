# Paused Scheduler Lock Fixture

The observed failure reported only that the lock waiter settled, discarding whether it resolved or rejected. The fixture gave the holder 200 ms of allowed silence from its initial heartbeat, including parent setup and process identity probes before the pause receipt existed. I introduced a 240 ms setup delay to reproduce the same assertion, and exposed the swallowed outcome: `SchedulerLockHolderSilentV1`. The kernel lock was not stolen. The exact original failure did not preserve its outcome, so the reproduction establishes a concrete fixture race consistent with it, rather than proving its historical cause.

The fixture now deliberately delays setup, stops and verifies the actual holder, and establishes the modeled holder heartbeat at the receipt start while the kernel lock remains held. After waiting beyond the silence threshold, it races the real lock-wait callback against resolution or rejection, instead of assuming a 50 ms sleep proves a wait. It resumes the holder and verifies the waiter acquires the lock. Production behavior is unchanged; late pauses must not revive already silent holders.

Validation: the four focused scheduler pause, identity, handover and heartbeat files passed using `repo tools exec --light bun -- test`, with ticket-local TMPDIR: 29 passed, 0 failed. No heavy build was run.
