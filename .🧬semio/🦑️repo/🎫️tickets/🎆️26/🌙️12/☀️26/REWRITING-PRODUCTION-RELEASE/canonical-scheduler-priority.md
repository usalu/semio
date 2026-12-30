# Canonical release scheduler priority

At 19:37 UTC, official capacity status identified request `eMb8WzAvqSJ6hJ4ZpjfKyg` as the sole 2,304 MB waiter for native release `20261228T143913925Z-99949-azbkc0`, requester PID 99949 and waiter PID 541. The documented `repo scheduler prioritize` command assigned top priority to that exact existing request in `20261228T193728190Z-92606-rhnaqw`. The next capacity status showed the same request, its original arrival, the same minimum and `priority: top`.

The request keeps its original place and sizing, and running grants continue through the scheduler's normal lifecycle. The build remains at memory admission. At the next sampled evaluation it remained 1,952 MB short. This priority change does not add memory.

The scheduler printed a fleet inbox hint, but this launcher rejected that subcommand and lists no fleet-agent inbox route. [Queue custody](capacity-queue-1711.md) · [Existing host holders](mcp-holder-46621-1755.md) · [Semio backend return](semio-fleet-return-audit.md)

A capacity evaluation sampled at 19:47:29 listed the exact release request first with reason `memory` and all four following requests with reason `queue-order`. The top setting is active at admission. Native output still showed a memory wait after 19,252 seconds. The highest detailed post-change spare sample in the run log was 1,852 MB. The log suppresses repeated diagnoses, so it is not a continuous headroom record. [Native launcher inbox mismatch](fleet-agents-launcher-mismatch.md)
