# Edit Health Admission

The root snapshot door waits for edit health before capturing a consistent source snapshot. The policy limits the wait to 120 seconds. On expiry it reports that it gave up and continues to snapshot capture; the inherited `SEMIO_EDIT_HEALTH_WAITED=1` marker prevents a repeated child wait. Cancellation instead returns 130. The supported `SEMIO_EDIT_HEALTH=off` switch skips the wait, but is unnecessary for the already-running command and does not itself establish snapshot integrity.

Broken lane records stop blocking after 180 seconds without an updated check; the replica heartbeats broken lanes, so active failures can remain current. At the observed check, `repo fleet broken held` reported no held or refused changes; this is a separate status from edit-health records. Scheduler reported the parent’s 4096 MB grant active. Preserve the running handle and its source and Cargo lock receipts while it proceeds.

Sources: `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json`, `🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts`, `🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts`, and `🏗️build/📸️snapshot/🚪️door/🟦️.ts`.
