# React Graph Slot

Read-only diagnostics showed resident host PID 63800 with 3 clients and 2 in-flight requests. `repo leases status` identified live child PID 81313 holding the shared graph-facts shard 29 and exclusive build-graph scope 2912. The process was the host's Bun slice worker, with approximately 2.4 GiB resident memory. Host log progressed from 35 to 40 of 630 inferred owners while observed, including three running projects. These facts show live work occupying the shared in-process pool slot, rather than a stale filesystem lease. Status reported no distinct graph grant and an empty workers memory sample; that discrepancy alone does not establish a stale slot or checkpoint-resume defect. The host log previously recorded a graph-plan capacity admission, but the diagnostics do not establish which client owns the currently running slice.

The supported non-disruptive action is to leave the active worker and queued activation running. No graph, build, signal or configuration change was started during this inspection.

The available status and lease signatures did not identify which client submitted that worker or prove that the earlier 123-owner checkpoint was restored. The live inference progress is sufficient to leave the slot alone; no further diagnosis or intervention was performed.
