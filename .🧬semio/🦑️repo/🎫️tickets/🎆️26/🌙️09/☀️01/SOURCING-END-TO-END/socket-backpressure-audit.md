# Resident Socket Backpressure Reproduction

The live host log reports both 11 close and 11 drain listeners on a socket, without a stack or socket identity. The host service's send function writes first and, if the write returns false, adds one close and one drain listener that remove each other when either fires. Several progress producers do not await earlier sends.

The ticket-local `socket-backpressure-repro.test.ts` copies that minimal send behavior into a fake slow socket. Sixty-four concurrent sends each call write and install a listener pair even though every write reports backpressure; firing either drain or close resolves all 64 promises and removes all pairs. Both test cases passed under the light Bun route (10 assertions). This establishes that this send behavior does not itself bound the number of submitted writes or pending listeners when callers keep issuing sends, and that these listeners are cleaned up when one of the tested events arrives. It does not measure a real socket buffer, establish how many events the live service queued, prove that the warning came from this function, or prove a permanent leak.

A production change would need a per-connection bounded progress/coalescing policy with ordering and reliable control frames, and tests for a slow or disconnected reader. No live process or production source was changed.
