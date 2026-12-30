# Replay wire and atomic boundary cases

Added `replay-atomic-boundary.schema.json`, the neutral `replay-atomic-boundary.cases.json`, and `replay-atomic-boundary.test.ts`. The tests use the current `decodeDocumentBackboneEnvelopeBatchExact`, `atomicBackbonePart` and `AtomicDocumentAssembly`. Ajv validates the fixture; SQLite independently evaluates BLOB equality, document/actor/generation binding, physical extent, duplicate ordinals and arrival order.

The four ordinary cases exercise complete, truncated, empty and trailing input. Eleven atomic cases cover complete and incomplete groups, duplicate parts, reordered arrival, changed document/actor/generation, conflicting group digest, a truncated part, retirement before the next part and retirement during the asynchronous seal. The refusal cases that do not retire the owner also verify that the same legitimate assembly can finish afterward.

The real atomic transport accepts out-of-order arrival and returns the complete parts in canonical ordinal order. The neutral `arrivalRoster` field describes the supplied sequence, not a persisted history record. A future durable evidence format must specify and test its own canonical stored roster and exact binding; these tests do not establish that it exists or issues coverage. Actual durable save/reopen, authenticated content revision, witness revalidation, small paid grants and retirement remain unimplemented test targets. No fabricated writer/reader or positive archive coverage was added.

Run `20261229T150642137Z-27384-9319m1`: two tests and 56 assertions passed. No native compiler was started.

- Schema SHA-256: `a3f95da00da2346d4b099a8d0e35624bcafa537c76af82e1b048ca336bc785a2`
- Cases SHA-256: `e54197dfc9dc4b5aa73de25e3466095c132ee7572570f3dfecd509cbd0cf6f5b`
- Test SHA-256: `c541e231338f7ea3538cbb7f6bfe67151496d00da828debe18a9b37b73602a3a`
