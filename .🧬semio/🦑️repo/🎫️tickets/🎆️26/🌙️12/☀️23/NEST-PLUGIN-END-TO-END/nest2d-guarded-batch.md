# 2D guarded placement batches

ChangePlacements validates every expected/replacement pair against the same snapshot before producing one sparse diff. Duplicate keys, mismatched identities, missing targets and stale rows refuse the entire operation. Its one-operation inverse reverses all pairs; actual forward and inverse payloads are checked against the one-item store footprint before admission.

Grouped move, nudge, rotate, mirror, align, distribute, compact and fill now use that batch; the held drag/drop and turn release paths use it through guarded_moves. Selected and all-copy pin/unpin use the same guarded route. Solver-only rows expect absence, while authored rows expect their exact current state.

A neutral fixture and Rust unit test cover a second-row peer conflict, one-operation undo and text/binary/JSON round trips. An isolated stable-Rust harness ran the actual successor and inverse functions with typed stand-ins and passed conflict/undo; footprint and placement validation were stubbed. A JavaScript check confirmed fixture assumptions. Full crate, actual footprint, Store, solver and mounted UI tests were not run while the native build lane was occupied.
