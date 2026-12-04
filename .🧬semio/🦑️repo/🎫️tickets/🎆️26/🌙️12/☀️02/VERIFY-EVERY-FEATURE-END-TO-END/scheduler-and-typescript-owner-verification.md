# Scheduler and TypeScript Owner Verification

## Scheduler queue under concurrent use

The instrumented run of the existing 16 scheduler clients started them within roughly 266 ms of each other and measured a 1.343 maximum-to-minimum elapsed ratio for their equal-work phase. It recorded 192 results and reached an empty queue, removed holder and 23 journal rows. One cancellation-phase result carried EFAULT from a Windows directory-entry removal through the recursive-capable rm API. The fairness threshold remains 1.50.

The scheduler now uses the single-file unlink operation for queue entries and holder records, settling an already-missing file. It retries Windows sharing restrictions on file operations and preserves an unreadable queue row until it can distinguish a bad record from temporary I/O contention. A syntax-invalid row can still be removed. Failed acquisition releases the kernel lock even if queue cleanup fails. The actual Windows holder replacement, removal and preserved-existing-record cases passed after these changes. The full registered process soak and scheduler file-protocol suite were submitted again.

## WFC Bitmap package entry

The previous registered Bitmap build reached the producer and failed because its entry directory came from the pinned implementation checkout and lay outside the workspace authorized by the invocation. Choosing the invocation's workspace alone left those two roots mixed. The package script now resolves its implementation-relative owner within the authorized workspace, then validates the manifest and source there. Entries outside both roots are refused. Direct programmatic compiler calls still validate the package path they receive.

The exact two Windows roots reproduced the old producer refusal, then resolved the real WFC Bitmap owner and its source under the authorized workspace. The package binding suite passed four cases with 59 assertions and skipped two POSIX-only cases. A fresh canonical build has entered source snapshot capture. Public package publication and consumer verification remain pending.

## Registered scheduler checks

The actual Windows helper denied read sharing and confirmed a temporarily unreadable queue row remains in the queue. The original 16-process soak then passed in 92.5 seconds, including complete ticket settlement, deduplication, the unchanged 1.50 fairness limit, bounded journal and drained queue.

The wider scheduler suite exposed a test-race in the watcher scenario. A fixed delay let the producer publish the second update before the watcher had observed the first. The fixture now advances on actual attachment and progress observations, verifies the cancelled watcher settles first, and checks that the remaining watcher attaches once and sees both updates in order. The full suite passed all 34 tests on Windows.
