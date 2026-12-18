# Post-sweep image preflight

The coordinator reported that the read-only storage doctor saw six image receipts with absent payloads. A shallow local filesystem inspection of `.cache/b` did not return after more than 30 seconds; the inspected entry and reason for the block are not established. No image, inode, mount inventory or reclaimer event was obtained from this inspection. The pending read was reported to the coordinator.

The doctor report alone does not distinguish an absent backing, an inaccessible or blocked filesystem, a mount-namespace mismatch, or an owner-led retirement. No detach, cleanup, rebuild or other mutation is justified by this incomplete evidence. No new managed job or destructive operation was started.
