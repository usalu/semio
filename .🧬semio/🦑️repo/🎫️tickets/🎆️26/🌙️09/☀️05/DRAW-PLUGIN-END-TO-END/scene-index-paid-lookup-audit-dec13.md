# Scene Index Paid Lookup Audit — December 13

Read-only source review. The live Draw scene prepare file at `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🦀️.rs` scans prior nodes for duplicates at line 266 and performs an operand node scan in cycle traversal at line 372. Its `OwnedTable` at lines 20–29 also scans. These operations are not bounded per admitted turn.

`🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🗺️ordered-map/🔎️lookup-cursor/🦀️.rs` provides retained binary lookup with demand and original-work accounting, comparator/projection child lifecycle and paid closure. Its `🔢️bounded-ord/🦀️.rs` supplies `StringBoundedOrdCursor` and byte-metered `BoundedOrd for String`. However the existing ordered-map insert cursor shifts pages, so arbitrary incremental construction can still require quadratic total movement.

`🧰️framework/🔨️modules/🌱️value/🔑️hashed/🧮️scratch/🦀️.rs` provides fixed capacity, reservation demands, caller-initialized slots, slot view, vacant insertion and controlled retirement. Its direct `get` and `try_insert` hash whole keys and scan collisions synchronously; those methods are not bounded paid lookup cursors. A candidate must incrementally pay for hashing each UTF-8 byte, probing each slot and comparing collision keys, and preserve ownership and paid retirement. Such hashing has expected linear total work, but arbitrary collisions can still cause quadratic behavior unless the design proves an explicit collision bound or uses a deterministic bounded index.

No immediately reusable method was established that both constructs and queries the index with bounded turns and a worst-case subquadratic total. Static review only; no tests or product execution.
