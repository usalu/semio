# Background promotion memory cancellation

Run 20261217T082551595Z-57744-cj4dk8 was a light Python source read and completed exit 0. Its local output explicitly identifies PID 57771 as the background live-tree promotion while the command served retained snapshot ca5c0e170346. This associates the subsequently cancelled process with the promoter rather than the read body.

The reported Warden event measured that process at 5,098 MB against a 1,999 MB grant with 484 MB available, 12,995 MB compressed and 232.86 MB/s swap-out. The subsequent status reported recovery and no running or waiting work. This records the supplied telemetry; this audit did not independently retrieve the full event. It does not identify the allocation stage or prove why the tree exceeded its grant.

A light read can therefore trigger resource-intensive background promotion. Investigate the promoter capture phase and process-tree charge against the exact run and Warden event, preserving the cancellation and single-flight ownership; do not infer a root cause from the command label. No build or promotion was launched by this audit.
