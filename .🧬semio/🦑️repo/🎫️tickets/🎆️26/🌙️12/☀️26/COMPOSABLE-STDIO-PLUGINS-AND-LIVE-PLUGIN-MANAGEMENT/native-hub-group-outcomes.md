# Native Hub group outcomes

A Hub group now reports complete refusal as an install failure. This applies both to a group with no admissible members before staging and to a group whose candidates all fail later checks. A partial commit keeps the independently admitted members and reports the refused owners in English or German. The group-level success notice is reserved for a fully admitted change.

The portable native outcome cases cover full success, a harmless no-op, complete refusal and partial admission. The repository proof failed against the earlier wiring in `20261228T011541657Z-32214-zeng7n` and passed with the new settlement in `20261228T011631521Z-34002-stin20`. The same JSON is consumed by a Rust unit test. The complete edited Rust set parsed in `20261228T011700951Z-34949-zzsxl0` and the scoped whitespace check passed in `20261228T011700858Z-34948-f0h1iy`.

The exact fleet Cargo check reached the replica lookup and returned exit 2 because its source cut was unavailable (`20261228T011430368Z-30008-ag4duo`). The managed local Cargo run and no-resident-worker descriptor retry remain queued for memory. Fleet blocker `g1-m11-957` records the separately reproduced sealed host implementation digest mismatch.
