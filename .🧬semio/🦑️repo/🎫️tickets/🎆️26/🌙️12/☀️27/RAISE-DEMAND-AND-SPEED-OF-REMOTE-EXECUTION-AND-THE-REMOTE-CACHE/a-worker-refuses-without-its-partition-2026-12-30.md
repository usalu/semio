# 🧱️ A worker without its mounted partition takes no remote work

Task of remote-cache-exec, agreed with worker-readiness on 30 December 2026, 23:45. Not begun; after room-is-judged and the stages behind it. Facts from worker-readiness, read by them, not tried.

**Case:** g1-m18, 30 December: `.cache/b/d` was a plain folder without its image. The worker went on taking units and wrote their results there, which kept the repair (ten minutes without a write) waiting at least once, at 23:30:49.

**What to build**
- Before accepting EACH piece of work the worker asks whether the partition of its result folder is mounted. At the start is not enough: a running worker keeps the finished path (`RemoteExecutionBlobCacheV1`, `👷️worker/🟦️.ts` about line 443) and is never asked again.
- If not mounted: refuse, with the existing code `image-not-mounted` and `"partition":"d"` in the record. worker-readiness reads that word for self-healing.
- Only ask. Do NOT call `requireMachineImageMountedBelowV1` (`🏃️process/🏗️build/🏠️machine-state/🟦️.ts:86`): it mounts, and moves folders. The question is a comparison of devices (the mount folder lies on another device than its parent), as in `systemMachineImagePortsV1.mounted`. worker-readiness offers to export it as a pure question.
- Only partitions that are supposed to have an image count: macOS, and not those with `fixed.dir`. Otherwise every Linux worker would refuse everything.

**Red cases**
- plain folder where an image should be: refused with the code and the partition, nothing written into the folder
- the partition disappears while the worker runs: the next piece of work is refused, without a restart
- mounted again: work is accepted again, without a restart
- Linux, and a partition with `fixed.dir`: accepted as before

## Changed after a second look by worker-readiness (about midnight)

- The agent has a check and a word for this already: `partition-detached` (`👷️agent/🟦️.ts`, about line 189 to 195, `cacheAreaHomeV1` throws `CacheAreaDetachedError`; the agent then joins without a worker). It is asked once, at the start of the agent.
- So: use that word instead of `image-not-mounted`, and ask the same question again before each piece of work. No new export needed unless the check cannot be asked without side effects.
