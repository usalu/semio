# Native reclaim kick disagreement

The auto-reclaim suite fails because the native `ReclaimVectors` schema requires a nonempty `kicks` array but `🗑️unit-hashes/🧪️tests/🧫️fixtures/reclaim.json` only declares `vectors` and `followers`. The schema's kick rows require `logicalBytes` and a zero-or-one expected `kicks` value.

The current native `♻️reclaim/🦀️.rs` docstring says one kick follows a collection that removed logical bytes, but the live `Ports` has no kick port and `request` discards the collection's logical-byte return before remeasuring. No call to `kick::kick` or equivalent kick port exists in the native unit-hash area. Existing Rust fixture tests consume the `vectors` and `followers` sections; they do not exercise kick rows. The adjacent implementation and schema therefore do not establish matching kick behavior. The dormant image-specific `👟️kick` module alone is not proof that the directory-backed reclaim invokes it.

No fixture or schema was changed: adding rows asserting a kick would hide a real disagreement, and claiming zero merely to satisfy the schema would contradict the authored native contract. The 8/9 auto-reclaim result stays red pending an explicit coherent decision by the native reclaim owner to restore a proven kick workflow or retire the image-specific contract and its schema. No Cargo build or live GC was run.
