# Folder revalidation owner

The open and activation callers now share a tracked latest-wins folder reader. Each distinct active or queued promise is transferred to an attached actor's mutation barrier. Failed reads before attachment invalidate a newly attached actor; a later successful read allows a future attachment to recover. A change of actor or client, document closure, abort, and an unreadable or diverged folder fail the attached read's confirmation. The archive publication receipt remains separately owned.

The fixture covers transfer, prior failure, actor replacement, coalescing and recovery. The repo test-file request was started but timed out after 300 seconds without a result; no official test pass is claimed.

The owner now checks exact `artifacts` registry identity before scheduling, before deferred execution, at transfer, and at barrier confirmation. An in-memory TypeScript transpilation of the actual owner and latestWins passed independent Node assertions for coalescing, transfer, stale-runtime refusal, rejection and recovery. The repo test-file request timed out after 300 seconds without a result. `pollFolderOnce` itself does not check exact registry identity after its awaits; an already-started stale poll can still mutate or post, so its owner must separately guard those side effects.
