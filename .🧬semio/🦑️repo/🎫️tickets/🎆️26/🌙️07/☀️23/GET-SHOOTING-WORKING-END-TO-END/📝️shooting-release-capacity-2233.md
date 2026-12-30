# 900 MB release admission

At 22:33–22:34 UTC the replacement run 20261229T223248033Z-7401-yjjisc had not reached its requested 900 MB capacity reservation. Its matching first tool-door waiter was PID 7404, ID 86f0a1c486249a96f1e9638b63a3c39f, interactive then top priority, minimum 512 MB; its start timestamp was three milliseconds after the supervisor and the run output independently named that same 512 MB wait. The latest status remained memory blocked, and no 900 MB inner waiter was present.

Fleet host summary marked g1-m12 and g1-m16 free, but readiness explicitly reported m12 readiness loop stale by 11,018 minutes and m16 native stage degraded because its dependencies image needs 27,890 MiB against 19,040 MiB free. Free status alone does not establish a transferable Wasm release route. No build, worker state, priority, or queue was changed during this audit.
