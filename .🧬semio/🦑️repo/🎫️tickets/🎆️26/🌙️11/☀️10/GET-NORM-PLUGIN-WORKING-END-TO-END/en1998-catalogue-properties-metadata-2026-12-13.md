# EN 1998 Catalogue Properties Metadata

The Properties route passed generic EN 1998 metadata, so catalogue input paths did not receive their declared bilingual labels, control types and units. It now resolves case-input metadata from `En1998Cases::vocabulary()` first, applies native `EDIT_RULES.can_set_field` admission, and falls back to the existing EN 1998 metadata for other paths. Other editor windows retain their original metadata hooks.

The neutral `🔣️case-meta.json` fixture describes the C98-33 end-lap length numeric field in millimetres and its evidence-reference text field. The staged native unit test checks their type, bilingual labels, units and editable admission. Independent third-party `jsonschema` validation and a comparison with the authored catalogue vocabulary passed `20261213T063829216Z-7339-l1satc`. The Rust parser request `20261213T063837982Z-7622-io0n41` waited for host memory and was cancelled before admission; no native compilation or browser run was started.
