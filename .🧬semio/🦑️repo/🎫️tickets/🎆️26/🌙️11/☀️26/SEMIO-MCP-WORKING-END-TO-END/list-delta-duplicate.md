# List Delta Duplicate

The managed native build reached Rust compilation and reported E0428 for two `ListDeltaView` declarations in the mutation-diff owner. Both declarations had the same `Row`, `Key` and `Patch` associated types and the same 13 method signatures, in a different order. Removed only the later duplicate; the original public trait and its retained-list editor users remain unchanged.

A focused neutral source guard first detected two declarations, then passed one test and six assertions, using SQLite to verify the distinct method count and checking the complete method/type set. No Cargo build was launched; the managed Rust compile is the integration check.
