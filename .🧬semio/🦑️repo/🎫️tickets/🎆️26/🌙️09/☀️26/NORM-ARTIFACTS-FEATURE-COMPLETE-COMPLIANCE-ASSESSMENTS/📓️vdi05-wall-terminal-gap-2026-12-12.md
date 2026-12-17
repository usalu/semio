# VDI Part 5 Wall-Terminal Gap

## Evidence and scope

The November 10 ticket's `coverage-audit-2026-11-25.md` and `open-items-audit-2026-11-25.md` describe historical test and product-route evidence, not current full standard conformance. The September 26 ticket's `norm-spec-coverage-2026-11-21.md` makes the same distinction between declared trace roster, fully verified normative clauses and edition-specific publisher evidence. Neither warrants treating a historical build as a current acceptance result.

A small worthwhile next step is `VD-05-WALL-TERMINAL`, currently explicitly not modelled. The publisher's [Part 5 correction 05-0018, pages 20–21](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_05_luftdurchlaesse_092022.pdf#page=20), effective 2022-09-01 for the March 2020 edition, adds product-type index 16 for a wall air terminal and identifies construction form under record 200. It also leaves 17–99 reserved. The public correction table does not give the index's field position in record 100. The [VDI publisher page](https://www.vdi.de/en/home/vdi-standards/details/vdi-3805-blatt-5-product-data-exchange-in-the-building-services-air-openings) confirms the edition's air-terminal scope.

## Existing data and implementation seam

All paths below are under `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any` unless specified otherwise.

- `🧬️schema/📸️snapshot/📚️catalog-model/🦀️.rs` already exposes product sheet and ordered `NativeRecord` entries; `🧬️schema/📸️snapshot/🧮️sheet-attributes/🦀️.rs` stores each record family and its string fields. `🚪️io/📝️text/📸️snapshot/🦀️.rs` retains original fields but currently projects record 100 fields 1–4 into identity and sheet; it does not establish the Part 5 type-index position.
- `🧬️schema/💡️inferences/🧱️sheet-checks/🦀️.rs:493` mounts the Part 5 result path. The Part 27 correction declaration at lines 444–453 is an existing bilingual `UnverifiedBasis` example with a correction-month and profile gate. Add an equivalent Part 5 result only when the March 2020 edition and correction date are applicable, reporting the published type-16 declaration and 200 construction-form association. Do not select, reject, or rewrite an individual native field based on an assumed index offset. Exact profile/edition applicability should be checked against the active registry before implementation.
- `🧭️spec-trace/🦀️.rs` and `🧭️spec-trace/🔣️.json` hold the current explicit gap. Add a separate, bounded declaration trace; retain `VD-05-WALL-TERMINAL` as not modelled until the actual field layout is verified. Existing report evaluation carries the bilingual result through the regular product/check route. No new persisted field is needed for the informational declaration; a real selectable/editor classification needs a sourced representation and mutation, and must not invent one.
- `🧬️schema/💡️inferences/🧪️tests/🔬️published-record-corrections/🦀️.rs` is mounted as the `published-record-corrections` integration target by `🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml`. Extend its current Part 5 and Part 27 acceptance patterns with a neutral fixture for pre-effective/effective dates, applicable and legacy/unknown profiles, bilingual labels, and absence of an unsupported pass/fail. An independent SQLite projection can verify the edition/date gate and constant mapping; it cannot establish the native parser's field layout. Test ordinary product/report rendering and the native example path when the component slot is free.

## Defer boundary

The existing `VD-05-CURVE-ORDER` gap is superficially attractive: correction 05-0005 gives the point order and the local per-record check already validates individual 710.06 fields. However, the importer flattens records under each product and no verified association from a point to its 710.04/710.05 parent is retained. The corrected hierarchy alone does not establish a safe grouping for multiple parents; do not compare all adjacent product points or claim full curve-order conformance. Similar caution applies to cabinet/component association in `VD-32-CABINET-COMPONENT`.

This audit is read-only for production and does not claim the proposed declaration has been implemented or compiled.

## Follow-up: already disclosed

The root correction registry already says record 100 is a wall air terminal for 05-0018, and the existing unmodelled trace already states index 16. The proposed report adds only the record-200 association and does not reduce the count of unmodelled items. It is not the recommended next implementation. No typed Part 5 binding of record 100's type-index position was found; do not infer it from the generic importer. See `📓️vdi32-cabinet-component-gap-2026-12-12.md` for a stronger candidate.
