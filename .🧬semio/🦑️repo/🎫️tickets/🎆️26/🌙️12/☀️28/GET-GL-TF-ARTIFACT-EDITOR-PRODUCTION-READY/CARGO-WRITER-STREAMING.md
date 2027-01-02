# Cargo writer streaming

Cargo owner preparation tees stderr to the parent while retaining bounded separated diagnostics. The capture tee requires non-eliding bounded output, applies the existing admission-wait filter, serializes backpressured sink writes, and retains original control and cancellation. The launch no longer replays stderr on success.

The capture contract suite ran through a temporary owned-invocation wrapper via repo tools exec --light bun -- test: 12 passed, 171 assertions. The TCP handshake holds the child until the sink receives progress. Other cases cover delayed sink ordering, a final partial line, private admission records, nonzero status, independent CrossSpawn output, and cancellation. The normal repo test-file route remained parked and was cancelled. The temporary wrapper was removed.
