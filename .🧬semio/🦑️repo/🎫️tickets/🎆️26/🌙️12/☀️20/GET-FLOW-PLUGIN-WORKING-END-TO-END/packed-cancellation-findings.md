# Packed load cancellation isolation

Each page owns a random scope shared with its dedicated shard workers through WorkerOptions.name. Its notice and workers use only the scope's BroadcastChannel. Workers without a page scope load without joining an origin-wide channel. The worker script URL stays unchanged, preserving its HTTP cache key. Queued cache-lock requests receive the cancellation signal and publish a cancelled outcome before compilation begins.

The two-page isolation regression failed before the change because both loads were cancelled; the queued-lock regression also failed before the fix. The packed suite passed all 13 tests after the fixes. The existing generated shard worker lifecycle test passed with its mock worker scope lacking a name. A Chrome test confirmed two pages' distinct dedicated worker names and identical worker script URLs. The targeted typecheck was cancelled because of host capacity pressure.
