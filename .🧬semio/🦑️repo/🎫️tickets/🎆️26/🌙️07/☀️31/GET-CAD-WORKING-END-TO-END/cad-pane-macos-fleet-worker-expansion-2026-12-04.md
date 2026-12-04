# macOS fleet Pane worker expansion

Signed scheduler and replica queries showed g1-m15 and g1-m17 registered, compatible with the macOS ARM64 test operation, idle, under normal pressure, eligible for memory and caught up to the requester's cut. g1-m11 and g1-m14 refused on memory grounds. Three other registered Macs were excluded by memory or source-cut evidence.

I retired the original read-only waiter after an authenticated sample confirmed zero accepted writes and no usable capacity, and after confirming its log contained only the startup record. The original process ended without a submission. Its successor will try the two newly eligible workers first and retains the original workers as fallbacks. The authenticated cache gate, two consecutive eligible observations and signed result validation remain in force. The 11-test recovery harness passed and scoped whitespace checks passed.

Owner PID 60112; awaiting real cache writes and a caught-up macOS worker

The successor's cache baseline does not imply live capacity. The fresh sample at 2026-12-04T17:31:51.703Z reported 76,452,126,720 backing bytes free against 79,573,006,745 reserved and 0 accepted writes.

At 17:33:28 UTC the authenticated cache reported 76,551,659,520 bytes free on its backing volume, 3,021,347,225 bytes below reserve, with zero accepted writes. Pane had not submitted. The expanded Pane waiter, History verification and managed snapshot preview each stayed live through the bounded 55-second poll. History's compiler-image space gate and the preview's host-memory gate still held. Engagement remained in Cargo without a test verdict. Dev retained its graph plan at 18 completed owner checks, and port 6020 refused the direct check.

At 17:35:11 UTC the authenticated cache was still below reserve with 76,572,905,472 backing bytes free and zero accepted writes. The expanded Pane waiter, Dev launcher, and snapshot preview remained live through a bounded 55-second poll. History and Engagement both continued without named test verdicts. The direct Dev HTTP check on port 6020 was refused again.

A later authenticated fleet census showed g1-m15 refusing because of its own queued 5,632 MB request. g1-m17 was idle and claimable, with a reported memory width of three 1,536 MB units. This is a point-in-time capability observation, so the existing waiter still requires fresh samples before dispatch. At 17:39:15 UTC the cache was below reserve with 75,454,582,784 backing bytes free and zero accepted writes. The expanded Pane waiter, History observer, and snapshot preview remained live through the bounded 55-second poll. The native suites had no named verdict yet, and Dev was still retrying its graph read without a listener on port 6020.
