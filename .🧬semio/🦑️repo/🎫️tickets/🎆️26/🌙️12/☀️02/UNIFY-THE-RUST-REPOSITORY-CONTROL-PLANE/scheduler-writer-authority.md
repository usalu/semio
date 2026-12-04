# Scheduler Writer Authority

The native and TypeScript scheduler writers retain the same persistent `lock` file under the operating system's file lock. Both runtimes verify the original descriptor before publication, and the OS releases admission when a writer dies. Scheduler status still reads the checkpoint and journal without joining the writer queue.

The admitted scheduler transaction replays its checkpoint and journal, applies the due lifecycle and admission events, applies cancel or prioritize, then applies the next due events. The journal keeps the same sequence and event format. Both writers repair a torn suffix under the lock before appending, and native checkpoint compaction retains the crash-safe sequence cutover.

Capacity priorities use a second shared physical lock over the existing marks file. Prioritize retains the scheduler lock while it publishes the capacity marks, which keeps concurrent changes in journal order. If a process stops after publishing the scheduler event and before publishing the marks, its retry applies the missing marks without adding another priority event. Host-capacity waiters retain their existing admission and identity checks.

## Verification

- An isolated native holder excluded the TypeScript scheduler writer and died by SIGKILL. The TypeScript writer then committed. In the reverse direction, a TypeScript transaction excluded native acquisition until it was killed. The retry kept the same lock inode, repaired a torn journal suffix, and committed the next sequence.
- Forty TypeScript scheduler, lock and capacity-priority tests passed. The lock module passed Linux GNU and Windows GNU Rust metadata checks.
- The frozen optimized macOS `repo` frontend ran the native actions with Bun unavailable in its environment, alongside a separately invoked full TypeScript CLI. Ctrl-C while waiting for the TypeScript writer left the journal intact, and retry recorded the cancellation once. Ctrl-C after priority journal commit left the capacity mark uncommitted. A retry restored that mark without adding another event, and the TypeScript writer could restore agent priority. Both implementations observed the same marks and continuous committed event sequence. The suite also exercised live, schema-validated host capacity waiters by ID and by label.
- All mutations used isolated scheduler and capacity directories.
