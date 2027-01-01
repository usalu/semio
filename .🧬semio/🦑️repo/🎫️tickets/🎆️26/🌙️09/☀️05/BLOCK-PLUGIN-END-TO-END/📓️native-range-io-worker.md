# Shell native range worker

A bound native range can now move its original caller and scoped reader to the renderer's I/O maintenance lane. The worker uses one bounded, coalesced callback per turn. It parks while waiting for Shell's second membership query or publication. Shell uses a nonblocking lock to stage that query, test the fresh completed-body proof, and redeem an authorized response into the worker's own controlled vector slot.

Handle drop and explicit cancellation set a cancellation signal and request the worker's existing callback. They do not drop the worker owner or remove an active hook. Closure retires the response, the read job and its host witness before closing the original native caller. Only a terminal caller releases the registry slot and retires the hook. If cleanup cannot progress, the bounded slot remains occupied and the worker parks pending an explicit wake.

The neutral worker fixture checked fourteen cases covering bounded progress, parked revalidation, a resident response, cancellation, blocked cleanup, and terminal retirement. Its independent Lodash evaluator passed in managed run 20270101T093949816Z-44044-e37ny5. The changed Rust files were syntax-checked only. The existing full build reservation remains live and resource-gated.

The worker still needs to be started by the mounted positive-lease path. The opt-in shard sender can preserve its outgoing encoded allocation across native thread transport, but the renderer has not yet established funded custody. The generic actor mailbox cannot safely accept the resident paid response on a full or cancelled enqueue. Completing those links is required before one-shot native delivery.
