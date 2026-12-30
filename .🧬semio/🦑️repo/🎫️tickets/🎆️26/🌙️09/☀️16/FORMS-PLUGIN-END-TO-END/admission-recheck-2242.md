# Admission recheck

The capacity evaluator reported −1258 MB headroom before queued work, declining every request for memory, including the 512 MB command (1770 MB short) and 1169 MB Cargo request (2427 MB short). The older 3584 MB Cargo waiter has zero reservation while waiting; no evidence shows that removing it alone would fund a smaller producer at this sample. Worker m14 remains blocked in dependencies stage 3/7 on cache-custody compilation, m21 remains stage-held, and m16 and m18 remain native-degraded. No dispatch, cancellation or policy change was performed.
