# XLSX inverse revision module path

Stdio snapshot `265288aced06` could not resolve the replacement revision crate's `../../replacement-revision.rs`, which pointed inside `🧭️rev`. The real owner is `↩️retained-inverse/replacement-revision.rs`; the crate root now mounts it via `../../../replacement-revision.rs`. The resolved source declares all four re-exported public types. An independent XLSX-wide structural scan of 551 path attributes found this as the only missing target before correction.

No implementation or lifecycle behavior changed. No Cargo or compiler was run; fresh actual Stdio admission and compilation remain necessary.
