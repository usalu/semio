# Fail-closed replica-loss collection

The isolated zbp-replica-retention update set makes the automatic replica-lost collector return zero without walking or deleting the evidence. It does so unconditionally, including for a fenced replica, because this collector has no proven recovery-custody authority. Its schema explanation now states retention. The registry still labels the collector age-prune and retains the old age/count policy; this metadata taxonomy should be reconciled in a coordinated schema change before rollout.

The actual staged collector and staged test ran through a scoped Bun preload with live imports in 20261212T091647620Z-17669-y62wwu: one passing test, four assertions, including a Python stdlib check that all 40 unique, more-than-30-day-old files survived. The same test with the live baseline collector failed in 20261212T091701748Z-18020-yr5o0s, reporting 98,304 removed bytes. The two earlier preload attempts failed before executing the test and were corrected. The preload script remains in this ticket. Bun parsing and update digests were also verified.

A bounded search of the repository build-owner TypeScript and JSON found this single direct automatic age-based .cache/f/lost collector. It does not prove absence across all repository modules or identify the generation of the active sealed collector. No live source, process, Warden, image, or existing evidence was changed. Activation needs fresh preimage verification, normal stage validation, coordinated taxonomy and controlled Warden/collector seal handover.

Collector SHA-256: 218fc53908da5cd48826c693dbdd06bc102f691d6cd5b43467c53162d289229d. Test: a80b502b71feb08a627292b7cc2795c6ee1c7c65746d89a850f50dc6029d3420. Schema: 01ffeaed3f77f3e661ac53faf7fa6aee91ea0a37b5e7a0687da8d91be75aa8f2.
