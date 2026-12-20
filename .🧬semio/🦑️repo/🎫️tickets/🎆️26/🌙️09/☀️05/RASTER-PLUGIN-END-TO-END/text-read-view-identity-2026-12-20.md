# Text Read View Identity Repair

The descriptor emitter on cut `24d2332a0cc2` failed because diagnostic list custody called `TextReadView::identity` while the live paged-text owner lacked it. g1-m04’s diagnostic list matched live byte-for-byte; its paged-text owner differed only by the authored identity method. Restored that method, returning the representation tag, borrowed source address and byte extent without holding a reference across turns.

Added a language-neutral identity fixture and Rust law covering same original, equal-content distinct allocation, changed extent and representation. An independent Python UTF-8 length check passed (run `20261220T130607782Z-57019-npexv2`); Rust tests and canonical compilation remain pending. No Cargo build was started.
