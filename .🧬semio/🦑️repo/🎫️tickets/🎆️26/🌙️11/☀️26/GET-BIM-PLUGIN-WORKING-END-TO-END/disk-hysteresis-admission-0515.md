# Disk Hysteresis and Admission at 05:15 UTC

Fresh `repo capacity status` disk sample at 05:15:02 UTC: free 20,640,456,704 bytes, lookahead 4,682,150,912, hard 14,495,514,624, soft 26,843,545,600, target 31,675,383,808, prior/published level hard, all five images OK and inode free 201,566,960 versus hard 4,071,126. A hard host GC was already running.

`decideDiskWatermarkV1` judges free minus lookahead: 15,958,305,792. Hysteresis is target minus soft = 4,831,838,208; previous hard remains hard while judged free is below 19,327,352,832. Therefore the published hard level is consistent despite actual free exceeding the hard mark. The 05:13 rounded sample likewise gives 16.12 GB judged, below this exit threshold, assuming unchanged marks.

Hard classification alone does not establish a block on planning or admission. `awaitDiskWatermarkV1` separately tests actual host free against hard plus estimated host growth (or the emergency floor for a known image with no host growth), image free against image hard plus need, and inode hard plus need. Image level OK alone does not establish that a particular command meets its added need. Exact need and consumer path are needed to prove any disk wait; no planning command was started.

The same 05:15 capacity snapshot explicitly evaluates the registered `test-file cargo-test` waiter as wait/reason memory: headroom -1,154 MB, 1,403 MB minimum, floor 3,276 MB. RAM Warden was calm with hold false and normal pressure; this separate scheduler memory decision is the observed admission blocker. No cleanup was triggered by this audit.
