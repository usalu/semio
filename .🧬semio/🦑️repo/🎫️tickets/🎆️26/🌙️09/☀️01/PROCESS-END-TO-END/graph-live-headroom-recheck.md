# Live graph headroom recheck

The mounted graph image had 39,419,904 bytes free by `statfs`. The prior dry run `20261228T031240314Z-46849-91clb3` found zero eligible blocks and one busy group. No alternate safe collector or inactive scope was established.

`inference/progress` and `inference/selections` each contain only scope `b9f87535039991e9144808daf7cf66a53507d8c0c06a075a158b1bdcd29bec72`. The progress scope contains 246 entries totaling 2,496,378,260 logical bytes, with mtimes between 02:24:15 and 03:03:25 UTC. The selected root contains 24 partial files with the same digest. The inflight record binds this selection to PID 19104. `repo leases status` identifies that PID as the progressing graph slice worker, parent PID 8002, holding the shared graph image and facts and the exclusive graph scope. These are protected active-scope checkpoints, not a separately visible retired scope; their mtimes alone do not prove each file is currently being written.

`selected/persist/graph-persist` contains 337 owner entries. The documented pressure port preserves live and uncertain holders and the separate owner packs with dead-pin grace. No bounded metadata establishes these owner entries as disposable or identifies an older eligible sibling. Nothing was deleted, mounted, stopped, or admitted for this inspection.
