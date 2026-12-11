# Local fleet worker check

The coordinator named g1-m08 among the workers needing a human restart. The local hostname and daemon lock both identified this machine as g1-m08. The lock named daemon PID 87155. Its heartbeat and ready record agreed with the live process.

The running boot supervisor was PID 58885. Its state reported boot version 12 and a worktree child. The installed boot entry reported version 14. The child had restarted earlier while the same boot supervisor remained active. This check made no process changes.

## Supervisor observation at 15:28 UTC

The daemon lock still identifies this worker as `g1-m08`. It recorded PID `86307`, different from the earlier observed PIDs. The lock's `version` is the lock format field. No manual restart was performed as part of this check, and the worker's current upgrade stage was not established.

## Worker recheck at 16:21 UTC

The checkout still identifies the machine as g1-m08, and the daemon lock recorded PID 15735. That process was present and was observed in an uninterruptible wait. The daemon PID had already changed since the 15:28 check. No manual restart was performed, and neither the bridge snapshot nor the upgraded stage was verified.

## Worker recheck at 16:24 UTC

The same supervisor, PID 58885, had replaced the previous child with PID 42611. The boot heartbeat and ready record agreed with the daemon lock, and the heartbeat still identifies its source as the worktree. The local supervisor record explicitly attributes a previous restart of PID 86307 to a blocked loop. The check made no process changes. It confirms automatic restarts on the affected machine, without establishing that the coordinator's staged upgrade was applied.

## Worker recheck at 17:19 UTC

The host name and daemon lock still identify `g1-m08`. Supervisor PID 58885 had replaced the earlier child with PID 79866. The ready record names the same PID. The child was in an uninterruptible wait when inspected. The fleet status reader returned a partial report that still flags this replica as behind. The staged upgrade is unconfirmed. This check made no process changes.

## Worker recheck at 18:11 UTC

The hostname still identifies `g1-m08`, an affected worker in the coordinator's list. The local daemon lock recorded PID 24221 under the same boot supervisor, PID 58885. The process was alive in an uninterruptible wait when sampled. The replica status command had yet to return, and the staged upgrade remains unconfirmed. This check made no process changes.

## Worker recheck at 18:48 UTC

The daemon lock, boot heartbeat and ready record agreed on PID 52578 under supervisor PID 58885. The heartbeat still described a worktree child. The process was in an uninterruptible wait when sampled. The staged upgrade remains unconfirmed. This check made no process changes.

## Worker recheck at 19:31 UTC

The hostname and daemon lock both identify this machine as g1-m08, one of the workers named by the coordinator. The lock, current heartbeat and ready record all named PID 30237 under supervisor PID 58885. The heartbeat reported a running worktree child and the stage file was present. Stage activation and bridge snapshot receipt remain unverified. The daemon PID changed since the preceding check. This check made no process changes.

## 22:05 UTC

The checkout hostname still identifies g1-m08. The local daemon lock recorded PID 6615 under the existing supervisor PID 58885. The lock had been refreshed two seconds before inspection, and the OS reported the child in an uninterruptible wait. The check did not establish the completion of the staged upgrade or bridge snapshot receipt. No process changes were made.
