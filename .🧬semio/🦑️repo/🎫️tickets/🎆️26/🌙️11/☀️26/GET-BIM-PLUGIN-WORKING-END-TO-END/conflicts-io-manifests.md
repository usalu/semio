# 🧩️ Conflict resolution: io-manifests (`~/.frz/features1223-r1`)

No conflict markers remain anywhere in the merged tree. Nothing was compiled or tested.

## Resolved
- Manifests (`Cargo.toml`, `📜️script.ts`): union of both sides, `mut-any-193` kept in number order, one merged `testkit` list each.
- `.dsl.semio` demo/house/office: both sides kept, underlay blocks after `groups` to match the snapshot field order.
- Mutation protocol and grammar: union, tags unchanged and unique.
- PDF export: the feature's per-element pens adapted to `PdfContent` and `Ink<'_, '_>`. Notes export: union, no duplicate codes.
- SQLite (`.rs`, `.sql`, `.ts`, schema string): union, `shape(source,88)`, underlays at source fields 66–68, later fields shifted by 3. `view hidden` stays removed (the feature dropped it).

## Fixed on the way (broken in the feature copy)
- `inferences/🛝️ramp-runs` `Cargo.toml`: unclosed `testkit` array.
- `✏️editor/🧩️entities` `Cargo.toml`: seven mutation paths one `../` too deep.
- SQLite `WIDTHS`: `bim_element_number` missing (admission would refuse it), `bim_project` 20 → 21.
- Mutation grammar: 20 ops present in the protocol were missing.

## Checks
- Bim workspace: no crate declared twice, no missing path or `workspace = true` dependency, no non-dev dependency cycle; all script package names exist.
- `🗄️.sql` runs in python `sqlite3` (171 tables); column counts match `WIDTHS`; the TS schema string equals the SQL.
- `rustfmt --check` (syntax) and TypeScript parse are clean on the edited Rust/TS files.

## Open for the integrator
- The SQLite positions depend on the merged `ModelSnapshot` order (`groups`, underlay ×3, `pins`, …). If the schema resolver reorders it, update `📏️cells`, the two read/write lists and the `.dsl.semio` assets.
- `📜️script.ts` `packages` omits 13 bim crates (for example `sqlite-schema`, `hubs`, `sun`); left as found.
