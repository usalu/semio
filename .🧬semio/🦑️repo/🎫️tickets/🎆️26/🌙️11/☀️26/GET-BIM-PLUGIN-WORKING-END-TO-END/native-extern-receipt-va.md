# Native Extern Receipt Codec

Narrow ordinary stage va extends the native UnitRow with optional ordered extern observations. Each observed extern has an exact name and path and a lowercase SHA-256; name and path are interned in the existing receipt string table. None is omitted while Some(empty) emits an empty array. Native observe() has no authenticated extern capture and therefore leaves it absent. The native decoder rejects invalid array, row shape, indices and digest; the encoder also validates each digest.

Unit leaf proof retains old leaves for absent evidence and adds a presence marker plus indexed extern rows for present evidence, normalizing the path using the existing provenance rule. Indexed rows preserve ordering and duplicates despite the row digest sort. UnitRow equality includes the observation. The focused Rust test covers round-trip, absent versus empty, duplicate and reordered rows, invalid fields, missing keys and invalid digest.

Rustfmt parsed both staged files in run 20261212T045745413Z-91483-bvv8ga. Source post SHA-256 44dacab6d897aa12d60601372aba9fbd8f80387eb54ef0e4c41d52864248daf1; test post SHA-256 0b778d799c2af9babd4f24b203fcb626ebb64a6a6d1b6331a613c579930d75d0. Base/live hashes matched. No Cargo build or Rust test ran. This stage does not capture externs or prove the raw WASM dependency chain.
