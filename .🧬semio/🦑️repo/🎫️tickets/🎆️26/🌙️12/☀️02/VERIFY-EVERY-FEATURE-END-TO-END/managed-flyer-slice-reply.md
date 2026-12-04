# Managed Flyer Slice Reply Recovery

The managed Flyer command terminated with exit 1 and resident failure reference `28d91b1a`. The last worker diagnostic reported a selected graph exchange outcome of `unreachable` after 424,164 ms. The exchange code treats that outcome as a local-read fallback. After the fallback, the resident pool observed worker exit code 0 without a terminal result. The failed run emitted no Flyer publication receipt.

The current process transport drains the IPC result and pending graph-file reads before recording the exit. A synthetic Bun probe reproduced clean exit without a reply when it unreferenced the channel during detached asynchronous work. The probe delivered the reply when the same operation was awaited at module scope, as the current worker does. The production exit trigger therefore remains unproven.

The pool now sends an exit-zero worker with a missing reply through existing bounded recovery. It accepts a graph only from the terminal reply and classifies repeated clean exits under one stable cause. Nonzero failures follow their existing rules. The red fixture produced two failures, one for recovery and one for the repeated-exit bound, while the case with a first-attempt reply passed. The fixture uses SQLite's JSON table as an independent attempt-count oracle. The restart test harness now uses injected warden state, and its restart progress assertion uses a synthetic clock so load on the host does not change the expected elapsed time.

Managed TeX material preparation remained active behind the existing graph owner when last checked. The local browser FEM servers remained available. No second compiler or graph run was started for Flyer.

The final Windows restart suite passed all 11 tests and 53 assertions in 3.20 seconds. Injecting the process-list port into synthetic worker tests removed repeated CIM scans. The three terminal-reply cases dropped from roughly 16.5 seconds combined in the initial green selection to about 30 milliseconds combined in the final suite. Production still observes real processes for orphan cleanup.
