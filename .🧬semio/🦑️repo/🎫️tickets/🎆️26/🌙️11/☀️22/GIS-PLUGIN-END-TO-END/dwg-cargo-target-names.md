# DWG Cargo Target Names

The three DWG packages in the GIS closure retain their package identities while their library targets use the compact names `semio_stdio_dwg_snapshot_objects_associativity`, `semio_stdio_dwg_snapshot_objects_constraints`, and `semio_stdio_dwg_read_objects_dynamic_blocks`. Their DWG workspace dependency definitions explicitly name their packages, preserving the existing dependency aliases.

A read-only independent Bun TOML audit parsed 5,565 visible authored Cargo manifests and checked 23 dependency edges and all three package and target names. Every applicable direct path edge has an explicit package identity and inherited edges use the workspace definitions. No Cargo build was run and no lockfile was changed. The central Cargo alias regression is owned separately.
