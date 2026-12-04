# Fleet Backlog Latency

## Journal work

The live backlog probe spent 657 ms reading replica lag and 1,276 ms scanning the 24-hour ticket activity for 2,101 paths. The lag reader had enforced the configured sample only after decoding each source’s complete backlog. It now supplies the remaining sample allowance to the existing journal cursor and stops at that bound. The authoritative origin head still determines the readable journal bytes.

The existing fleet reader now asks the launcher-bound Rust task to scan recent physical journal segments for possible tool-output records. The native task reads four origins concurrently with bounded input and observation sizes. TypeScript still classifies ticket paths, resolves rewrite counts and newest sizes, and ranks findings through the authored watch policy. Replica lag and ticket activity can publish independently. On timeout or cancellation the last completed observations remain available to fleet status.

## Live measurements

Three isolated reads against the live store gave a 1.276-second median with the bounded TypeScript reader and 0.493 seconds with the native activity scan. Both reported the same empty finding sets at that measurement time.

The first loaded-host public full-detail series had a 5.798-second median, compared with 5.103 seconds in the prior series. The two slow runs reached the fleet deadline late and several independent sources failed together, including native rates. A separate first-output series returned the default JSON summary in a 5.041-second median and full JSON detail in 5.072 seconds. Backlog completed in all six of those runs. A comfortably sub-five-second full response was not established. [Backlog measurement](trace-fleet-backlog.mjs) · [Public measurement](trace-fleet-human.mjs)

## Verification

The neutral fixture reproduced an invalid journal event beyond the configured sample. Only the original unbounded loop attempted to decode it. The native scan matched the TypeScript policy on two origins, an equal-time rewrite, a too-old event, a generated file and a non-output extension. Ajv validated the native process messages. Cancellation retained the first published findings. The combined fleet and backlog suites passed 50 tests with 6,197 assertions, and all six focused backlog tests passed against the final macOS binary.

An actual disconnected Linux ARM64 kernel verified the native journal observations against the same physical fixture and their clock boundaries. The native backlog task ran in 4.82 ms in the first boot and 6.92 ms with the final binary. Both boots covered the workers and rates tasks. Native Windows execution remains unverified. [Guest runner](run-linux-guest.py) · [Guest probe](linux-guest-probe.go)
