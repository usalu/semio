# Frozen adjacency conflict rendering

The check-results owner now documents `architect.check-render.v1` and its conflict ordering, English/German messages, IEEE behavior, diagnostic/finding routing and grouped page semantics. The existing typed `AdjacencyConflictMessage::render` is already shared by global and grouped traversal, so no additional runtime renderer was introduced. The neutral fixture covers all classes, both directed paired distances, duplicate/empty attribution, signed zero, finite extremes, infinities, and NaN suppression.

The SQLite/Ajv oracle passes (receipt `20261227T020018433Z-49800-k1j3ca`). A lightweight `rustc` harness extracted the actual production renderer and checked all fourteen vectors in both languages, including extreme formatting (receipt `20261227T020120067Z-52456-x9qq8i`). The committed native regression exercises production snapshot global/grouped pages and validation diagnostic routing with the same fixture; full native workspace execution remains pending and is not claimed. Existing grouping/count isolated parity was verified separately in `compact-adjacency-inference.md`. No persistence or browser runtime was changed.

The committed native regression passed rustfmt syntax parsing (receipt `20261227T020226878Z-55326-d92s6p`); this is not a native type-check or execution.
