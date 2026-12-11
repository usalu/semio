# VDI 3805 Part 27 identity disclosure

[Correction 27-0001](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_27_hydr-deckenstrahlheizung_072025b.pdf#page=2) applies from July 2025 and identifies record 100 field 2 as equipment-type index. The current native importer instead interprets that position as manufacturer identity. For a Part 27 product containing a 100 record, the report now exposes this exact mismatch in both languages as `UnverifiedBasis`. Its registry and overview trace identify the numbered correction. The finding is not emitted before the correction month or for other sheets and record families.

The actual Rust scope predicate and independent SQLite agreed on six neutral scope/date cases; the registry witness matched 13 publisher records. The existing actual parser/serializer witness reproduces short-100 rejection and loss/rewrite scenarios with explicitly synthetic headers, and remains a bounded counterexample rather than a certified manufacturer-file example. A rejected import cannot produce this product report. Complete Part 1 and Part 27 hierarchy, identity encoding and representative manufacturer files are still needed before the importer can safely support the publisher's format.

The [Part 24 correction 24-0005](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_24_stellantriebe_102020.pdf) renames connection designations but does not state their 970.01 field ordinal. The public Part 24 preview confirms its Part 1:2011-10 citation; no matching authoritative base layout was found. No field position was inferred from another part.

A native report regression was added, and canonical Rust trace regenerated. The coordinated native Cargo run was not duplicated.
