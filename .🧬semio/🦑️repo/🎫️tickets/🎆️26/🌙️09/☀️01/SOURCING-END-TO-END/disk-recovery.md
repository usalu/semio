# Sourcing Disk Recovery Handoff

The exact queued Sourcing restart independently requires the matching Hub PID marker and terminal exit marker, both Hub PID 80444 and native worker PID 88839 to be absent, and less than 14.8 GiB available before starting the repository Bun recovery. Recovery rechecks free space on the checkout snapshot volume before each of the two authorized old IDs. A failed, skipped or timed-out recovery leaves the ordinary Sourcing launch in place. The helper call has a 180-second timeout. The guard checks the Hub processes for existence without sending them a signal.

The repository single-generation retirement primitive uses the collector's existing nonblocking exclusive generation lease, live-holder recheck, atomic rename, and tombstone cleanup. The broad collector now calls that same primitive. Other generations, stage directories, and compiler lanes are outside the retirement request.

Verification: the isolated Bun fixture retired the unheld target, retained a live-held target, and preserved unrelated and future generations and an unrelated stage. The Python guard fixture covered owner and worker liveness, terminal marker, low-space threshold, and the exact restart name. No live snapshot was pruned during verification.
