# Fleet daemon impact

The local checkout daemon lock reports fleet identity `g1-m15` and PID 18262. The process was live when checked. The coordinator lists g1-m15 under partial upgrade failed self-check, so this machine is in the affected set. This check compares current local identity with the coordinator list. It does not rerun the upgrade self-check or establish whether a restart is still required after the process start at 05:20:47 Pacific. No daemon restart was performed.
