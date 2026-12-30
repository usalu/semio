# Active definition roster epoch — 29 December

The sole production writer of `CONTRIBUTED.active` is `activate_definitions`. The roster now stores a private checked `Option<u64>` epoch beside the active map under the same mutex. Every activation call advances it before changing the roster, including no-op calls, so old observations are invalidated conservatively. Overflow transitions to `None` permanently; ordinary active-map and catalog behavior is preserved. No public epoch token, pointer, authority or evaluator was introduced.

The neutral fixture covers normal churn, the u64 boundary and permanent unavailable state; the independent Ajv and BigInt oracle passed all four sequences. Authored Rust laws also exercise a local A→B→A transition reusing the original source allocation. Rust tests were not run while the managed native build owns the queue.

The epoch is currently an internal prerequisite only. A future adapter must read and compare it under this same lock, admit the actual `ArcLease` with a paid original-source projection, validate the row/givens and exact allocation throughout each bounded turn, refuse unavailable epochs, and retire aliases under the original effect. This change alone authorizes no measurement or stock export.
