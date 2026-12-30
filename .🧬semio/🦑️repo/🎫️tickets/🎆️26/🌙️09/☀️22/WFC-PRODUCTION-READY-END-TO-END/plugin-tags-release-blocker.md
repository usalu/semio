# Plugin tags release blocker

Restored the missing TypeScript tag selector using the existing Rust contract: exact tag membership, unique IDs and stable code-point order. The TypeScript manifest permits omitted tags. A focused Bun check passed for case-sensitive matches, duplicates, sorting and omitted tags; the live manifest imports successfully. The Rust module references a tag fixture test directory absent from this tree, so that fixture was unavailable. No native build was started.
