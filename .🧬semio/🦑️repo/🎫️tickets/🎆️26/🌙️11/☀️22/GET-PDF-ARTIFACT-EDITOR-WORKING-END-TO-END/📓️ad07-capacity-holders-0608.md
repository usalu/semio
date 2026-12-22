# ad07 Capacity Holders

Read-only checks around 06:07–06:08 UTC found launcher PID 25074 still awaiting its top-priority 1,024 MB request. A brief broker evaluation said `fits` with 121 MB spare, but a subsequent sample again showed `memory`, no grant; that transient evaluation is not an admission. The native status returned no idle grants.

The five MCP roots 80735, 80741, 81010, 81002 and 81006 remain live with owned image leases marked progressing and separate 1,792 MB catalog children queued. Installer PID 50448 remains live; its child 50595 reports `cargo:release-compiler` 565/593 and progressing. Sidecar PID 49784 is an ancestor of that installer (49784 → 49785 → 49902 → 49912 → 50447 → 50448), so its approximately 1,998 MB process-tree observation overlaps the installer and cannot be treated as an independent reclaimable job.

Graph service PID 40438 reports zero workspaces, zero running or waiting plans, and the documented launchd-owned idle retirement after 1,800 seconds. It remains alive with an owned image lease; this sample alone is not a stale or atomic idle-reclaim verdict. No verified finished holder or presently eligible idle-reclaim target was identified. No process, priority, capacity or configuration action was performed.

Evidence: `repo service host status` run `20261221T060748210Z-69237-7eafb7`; process-tree run `20261221T060809032Z-70663-osp7t9`; read-only Repo capacity and lease status around the same time.
