# Waiting queue retirement audit

- No waiting job was established as both obsolete and safe to retire. Draw producer PID 88657 requests 1280 MB and is blocked on memory; PID 88798 requests 1152 MB and is blocked by queue order. Both are pinned by the active release chain.
- The queued stroke-gradient test `50c971a9-2033-44c8-8880-2407a5c068a0` has three tickets. Mounted preview test `bf4c0cbe-72f6-41eb-b3b5-2373ccb97f70` has nine tickets across two agents. Navigator, inspector, and picture test jobs each have one ticket but no verified successor verdict was found; age alone does not establish obsolescence.
- Capacity waiters PIDs 99052, 56054, 49259, and 95725 were reported as Cargo without an attributable agent in the fleet view; they cannot be classified as this goal's obsolete jobs on that evidence. The sample reported −739 MB headroom. Waiting requests have no capacity grant, so removing one does not itself release its requested memory.
- This was read-only. No job was cancelled and no scheduler configuration was changed.
