# Standards Play graph fallback

The prior graph-worker status overran its displayed owner total because the publisher kept the maximum completed count across rounds and printed the current round total. The worker continued to read new owners. Fleet lookup counts tracked attempts and each attempt failed before the graph proceeded with local inference. The graph closure recheck has a bounded round count, but the outer graph refresh can repeat as unrelated live source changes alter the workspace. The active shared worker and queued tests were preserved.

`SEMIO_FLEET_GRAPH=off` disables the fleet graph port for a newly created graph worker when its environment receives the option. A resident service retains its existing environment. An immutable `repo run --source=snapshot` holds both graph and task source stable after capture. The current serve command forwards passthrough arguments after the run option boundary and therefore cannot select snapshot source with its passthrough form. Snapshot selection needs a parsed serve option forwarded as a run option. The normal Play server additionally needs fresh artifacts from all five standards components and matching activation lane receipts.

The normal Play route suite stays attached to the original supervisor until port 6033 is ready. An older activation receipt or a listening but unreconciled native fallback would leave acceptance unverified.

## Snapshot launch

The source supervisor now accepts and forwards the source option before the passthrough separator. The full supervisor suite passed 19 tests. The live-source Norms launch was stopped after continued graph-worker queuing and had never bound its port. The shared graph worker was preserved. The replacement norms-standards-snapshot has a live supervisor and an argv containing --source=snapshot. Its admission is waiting for host capacity. The browser test watcher is attached to the replacement.
