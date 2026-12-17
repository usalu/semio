# Warden hard escalation handoff

A stalled compact can be aborted by the pure hard-watermark decision. Its completion goes into image history while the next host decision again asks to start hard; the controller's compact-first branch then chose compact again. The new fake-port controller regression demonstrated this as expected host versus observed compact in run 20261210T202103641Z-19552-rhygfj.

A pending hard handoff now records an actual escalation. While hard pressure persists it prevents compact-first from overriding the pure host decision; it remains pending if the host-wide lease is unavailable, and clears only when the leased hard host reclaim starts or hard pressure ends / the controller is disabled. Normal decision, leases, cancellation, cooldown and non-escalated compaction remain in control. No running daemon was changed.

The neutral JSON fixture, AJV validation and independent SQLite threshold oracle pass the real controller cases (1 test / 14 assertions, 20261210T202122366Z-19947-fq6pu1). Existing exclusive reclaim and idle collector tests passed 2 / 14 (20261210T202131130Z-20127-kiv5ti); the existing authored controller trace scenarios passed 1 / 38 (20261210T202137136Z-20238-01gkvj). The active service must naturally restart or reload its source before it uses the change.

## Live owner handoff

The controller changed at 20:21:18 UTC. The live Bun warden launched as PID 20528 after the change with its normal `--handover 91094` argument. Its entry imports the real disk port from the live checkout, and that port imports the changed controller. No manual restart was performed. At 20:23 UTC `repo capacity status --json` from `20261210T202309841Z-21882-2tfgik` recorded one escalated dependency compaction immediately followed by a running hard host `cache gc` under that same warden. Counters were three starts, one escalation and one futile attempt. This verifies the actual transition. It does not show enough disk or memory has been recovered. The warden also reported `fseventsd` at 20,480 MB and its attempted restart refused. The authenticated Hub capacity child remained queued.

At 20:30 UTC the first hard host sweep after handoff recorded failure with zero measured reclaim. A later escalation again handed off to a hard host sweep. At 20:31 UTC the Hub wrapper and capacity child were still live at 76 minutes. Disk was roughly 12.6 GiB free and reported swap was 15,421 MB. The source change fixes the reclaim transition, and host memory still prevents CAD release admission.
