# Retained paths and cold plans that carry an XLSX address (H1b, 2026-12-23)

> **Corrected 2026-12-23 by an independent check (`retained-paths-status.md`): do not use this file as a reason to delete.** Some of the listed modules run in the product (worksheet identity and output, shared-string index and table, revision removal); the array path with progress and cancel was once registered in all three editors and was lost, not abandoned; single-cell insert, replace and remove are unfinished.

## Routing (verified in the source)
- The only Store preparation factory is `XlsxStoreSemantics` (E/🏭️store-preparation/📦️packages). Publication and replay take the
  retained factory only when `XlsxMutation::uses_retained_package_preparation()`, else the cold `ColdMutationApplyFactory`.
- `retained_package_route` (M/retained-relationship.rs) returns only ContentType, Relationship, Calculation
  (SetContentType, RemoveContentType, SetRelationship, RemoveRelationship, SetCalculationProperties).
  `XlsxPreparationRoute::{Insertion, Replacement, Removal}` are declared, never returned.
- Editors (base, strict, transitional) only call `admit_xlsx_document_store_owners`; hub composes these editors. No other factory.
- `XlsxEditor` native work (`xlsx_native_work`) is cell format, line commands, delimited. `create-array-formula` is the bounded
  reducer. `XlsxArrayCreationCommandWork` is started only by mounted-store tests.

## Paths
| Path | Address it carries | Called by | Needed with content-only revisions | Action |
|---|---|---|---|---|
| Retained scalar insert (M/🧳️retained-insert, M/🛡️source, retained-store/numeric-insert) | cell vacancy, worksheet digest | route `Insertion`, never returned | no | delete |
| Retained SetCell replacement (M/↩️retained-inverse + 🧭️rev, retained-store/replacement-*, draft/equality drive, selection, shared-*, inverse-views) | cell address, node path | route `Replacement`, never returned; `retained_replacement_native` law | no | delete |
| Retained cell removal (retained-inverse/📦️remove, retained-store/numeric-remove) | cell address | route `Removal`, never returned | no | delete |
| Retained array anchor source (retained-store/array-anchor-source) | array anchor / worksheet | nothing | no | delete |
| Store-preparation SetCell selector and request custody (shared-route, selection-native, request-custody, handback-native) | SetCell source | private modules nobody calls (handback-native is not even mounted) | no | delete |
| Original-source array pipeline (E/array-*.rs, 🧵️retained-source, 📖️worksheet-read, 🧮️reference-work, 🧮️workbook-formulas, 📚️workbook-source, 🎯️direct-work, 📐️destination-work, 🧮️range-cache, 🧩️sparse-apply, 🔢️numeric, 🎮️commands lookup/preview/worksheet-work) | worksheet and cell address, sheet digest | mounted-store tests only | no | delete (commands part: H1c) |
| Commands revision (E/🎮️commands/🔖️revision, crate anchor-revision) | none | no dependent crate | no | delete |
| Retained content type, relationship, calculation properties | none | live routes | yes, unchanged | keep |
| Cold plans (every other mutation) | yes | live | yes | port (H1a) |

## Consequence for "retained and cold accept, refuse and produce the same"
No live retained path carries an address, so there is nothing left to compare on addressed edits; the comparing laws of the deleted
paths go with them. The three live routes keep their laws. What is lost: the never-wired resumable (progress, cancel) array
creation; the product never had it, `create-array-formula` stays the bounded reducer.
