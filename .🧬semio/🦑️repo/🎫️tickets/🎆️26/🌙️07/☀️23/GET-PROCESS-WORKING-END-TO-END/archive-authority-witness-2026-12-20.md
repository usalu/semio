# Archive authority witness

The managed WASI build failed E0308 because mounted archive admission supplied four authority members while the receiving owner requires five. The missing member is the exact `(document_incarnation, store generation)` witness already passed to the archive producer and verified by maintenance for cancellation and publication. The sole mounted call now carries that same live witness, retaining operation, archive id, revision and source unchanged. Other archive admission callers intentionally pass no mounted authority.

A focused source check verified the producer, admission and maintenance use the same pair (`20261220T205123169Z-31089-8lqug3`). The typed-operations manifest passes `repo limits`. No Rust compile or test was started; managed WASI compilation remains required.
