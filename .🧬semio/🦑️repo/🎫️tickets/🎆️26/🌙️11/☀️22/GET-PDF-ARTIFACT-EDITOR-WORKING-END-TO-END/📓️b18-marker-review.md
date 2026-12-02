# B18 marker review

The remaining concrete capacity mismatch in the same mutation path is `Stage::Join` in `🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs`: it opens a native effect and calls `MutationMessageConcat::advance(g)` without passing its allocation marker. `📡️replication/🎮️mutation/📨️messages/🔗️concat/🦀️.rs` allocates `Vec::with_capacity(self.total)` on its first advance and reports that capacity in the returned progress. For nonempty diagnostics the effect therefore receives capacity without its physical marker. Empty batches have no allocated backing, so they do not prove this case.

The searched central diff constructor calls in the retained mutation subtree and paged Stage::Plan all pass the new marker parameter, including direct test constructors; no exact signature mismatch was found in that scope. No production source edits or Cargo runs were made during this review.

## PDF view field follow-through

`PdfViewTransientDiff` has String, u32, bool and Option<u32> fields. Beyond the nested `RetainedFieldPreparation` box birth already assigned to views, the traced clone route uses `RetainedFieldCursor` and `NativeProjectionBacking`, whose `NativeOwnedStorage::reserve_empty` records the allocator marker before native backing allocation and the exact layout on success. `StringCursor::advance_pure` similarly records the byte Vec's actual capacity; scalar advancement and sparse patch exchange copy or swap inline values, and `Option<u32>` delegates to the same field machinery. No additional concrete missing marker was found in that forward clone/commit path. This is a static review, not runtime proof.
