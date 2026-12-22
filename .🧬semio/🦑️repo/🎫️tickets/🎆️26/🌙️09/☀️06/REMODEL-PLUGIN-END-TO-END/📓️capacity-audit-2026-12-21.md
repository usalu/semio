# Capacity admission audit

The observed 64 MB failure log shows two admissions before `exactGrantRequired`: the TS callback read no live matching reservation (0 MB, 0 cores). Its stack line 174 belongs to an older bundled snapshot; the live check is line 147. This is evidence of a writer/reader or inherited grant mismatch, not enough to identify the precise first admission without tracing that executable.

At the recheck, `repo capacity status` reported 37 foreign older-format rows and 35,392 MB unavailable under the managed budget. Most rows charged 1,024 MB to PID 773; other live owners had their own rows. The reader calls the format older and unrecorded (reader version 9). It cannot safely infer that an individual child has exited from the daemon PID alone.

The current native supervisor initializes a physical ledger and owns its private scheduled child; the TS directory writer refuses a physical-store marker. The status reader can lift a previous-format row only if it validates and binds process start identity. Otherwise it retains a foreign row when its owner is alive and boot matches, or while an unrecognized owner heartbeat is fresh; it reclaims only stale rows. The duplicate suppression deliberately excludes foreign rows, so there is no authenticated child-level reconciliation for these rows in the observed path. Preserve the ledger and running owners.

The command help describes per-command reservations and a native path exists, but the live foreign charges prevent admission now. `repo tools exec --light` bypasses heavy admission and is suitable only for lightweight inspection; it does not supply the managed memory grant required by the builds. Neither disabling the governor nor deleting rows provides an equivalent managed reservation.
