# Capacity Queue Follow-Up

At the read-only scheduler observation around 14:41, the held Play Assets job `4bc7620a-2ca6-46c6-bf3f-2d56d1210e2e` had completed successfully and the held runner had advanced to the editor WASM task. The scheduler's own running and queued arrays were empty at that instant; host-capacity admission is a separate queue.

The subsequent capacity status sample reported budget-bound headroom of −892 MB. The DIN Cargo request needed at least 2,928 MB, the external graph plan 2,048 MB, and the held editor task's plan 512 MB; the latter was 1,404 MB short even before its work-phase growth. The status listed no idle grants. The owned Base `native-exec` grant was active with 1,099 MB observed and a nested 262 MB Cargo growth grant, while the other cited services belonged to the external development session. These are point-in-time observations and can change as units finish.

The documented `repo scheduler prioritize` can put a specific waiting capacity request ahead, but it does not supply missing headroom or reduce any admission floor; its top priority also prevents smaller requests from overtaking. At this sample neither a priority change nor a proven unused self-owned grant could admit the blocked work without changing a live workload. No job, service, reservation, queue priority or threshold was modified during this audit.
