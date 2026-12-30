# Document media source-unit split

`MediaDownloadPreparation` and `MediaDownloadRetirement` now reside in the existing natural-file-and-media-artifacts declaration owner. Their implementation moved intact, with its explicit imports; declaration app already reexports that owner and media export reexports the same public types. The destination already depends on the media declarations, job and ownership crates, so no manifest, Cargo.lock, archive request or host changes were needed. The split preserves a single canonical type identity and the paid retirement behavior.

Focused `repo limits` receipt `20261229T181600141Z-24337-eyopla` passed for document-media, declaration app and natural-file-media. Document-media host test closure was 258,623/262,144 source bytes and 3,608/4,000 lines; declaration app was 254,548/262,144 bytes; natural-file-media produced no near or over row. Active archive work may change these measurements. Type/import and reexport paths were checked statically; no native compilation or behavioral test was run for this move.

A potential alternative of moving media-operation refusal into media-artifact would add two direct edges across 176 existing standalone locks; that wider change was avoided. Existing declaration-media host-test closure independently exceeds its own source limits (receipt `20261229T181455212Z-22221-qxfr64`); this split does not change it.
