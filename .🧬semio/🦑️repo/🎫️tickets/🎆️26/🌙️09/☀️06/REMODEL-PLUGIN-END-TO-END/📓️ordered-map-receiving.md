# Ordered map owned receiving

The wire owner is `FieldValue::Map(Vec<(String, FieldValue)>)`. A bounded adapter must keep that original vector, select one key and value without copying their payloads, drive an `OwnedReceivingSlot<V>`, then move the map, key and decoded value into `RetainedOrderedMapInsertCursor`. Its comparison and page movement grants permit arbitrary input order. Duplicate-key refusal and cancellation must retain the cursor and all owners until its original close settles. The staged language-neutral law compares arbitrary-order results to serde JSON and checks full close.

The cursor exposes `requires_original_birth`, `requires_original_control`, `advance_original_into` and `close_original_into`, which require `OriginalRetirementCloseLoan`. The current `OwnedFieldReceiving::close_step` contract receives only a retained effect; a generic adapter cannot silently discard the original-retirement requirement. The safe bridge or contract extension must preserve the same Source through interrupted cursor and child cleanup.


## Fresh-page implementation

The draft avoids the original-map edit cursor: it sorts the original field rows in place with HeapSortCursor and incremental byte comparisons, rejects duplicates, decodes one value through OwnedReceivingSlot, and appends sorted pairs to newly allocated fixed pages. The language-neutral law compares arbitrary-order output to serde/BTreeMap and covers denial and cancellation. The first scanner compile reported one mutable-effect borrow error, corrected in live source; a warm retry is pending. The implementation and laws have not yet passed compilation or runtime validation.

The law now supplies 24 rows to cross the 16-entry page boundary. The fresh output reserves its contiguous page directory in one admitted allocation proportional to map size. A fixed per-turn capacity grant smaller than that directory cannot admit it; eliminating that limitation requires changing the directory representation or providing a bounded directory owner. The current native retry remains queued behind the shared memory gate.
