# 🪞️ Schema 1223: non-Rust mirrors (private copy `~/.frz/features1223`)

## What exists

| Area (under `✳️any`) | Written |
| --- | --- |
| `🧬️schema/{🟦️.ts,🔣️.json,🛰️.proto,🔗️.graphql}` | 7 new enums, added members, all new values/records/data enums, new record fields, `View.hidden` and `ViewCategoryList` gone, 18 maps |
| `🧬️schema/📸️snapshot/…` | 18 maps |
| `🧬️schema/🔺️diff/…` | 17 new patch + entry types (`ElementMembership` also in proto/GraphQL), changed `Project, Site, Material, View, Viewport, Stair` patches, 18 `ModelDiff` rows |
| `🧬️schema/🧬️mutations/…` | 46 new payloads (TS in the group files, proto tags 26000–26045 in §4 order, GraphQL, union `$ref`s), changed `set-project-info/site/material/view/viewport/stair` |
| `🧬️mutations/<leaf>/🧬️schema/🔣️.json` | 46 new (only this file per folder), 6 changed, EN and DE labels |
| `🚪️io/🪶️sqlite/📸️snapshot/{🗄️.sql,🟦️.ts,🗄️schema/🟦️.ts}` | 18 tables + 14 child tables, new columns, `bim_view_hidden` gone |

Also fixed in these files: `[object Object]` field names in the GraphQL data enums, `optional map<…>` in the mutation proto.

## Checks (`sh schema-mirrors-1223-verify.sh <overlay with tsconfig.json + 🧰️framework and node_modules links>`)

| Check | Result |
| --- | --- |
| JSON against `schema-fixtures-1223` | own draft-07 structural check (`jsonschema` not installed): all pass except fixture 20 |
| SQL in `sqlite3` | loads, 162 tables, embedded TS constant identical |
| `tsc` strict on the six TS mirrors | passes |
| Node: parsers, TS SQLite export → import with every new record and variant; rows inserted into `sqlite3` with CHECK and FK | equal; 4111 rows, no failure |
| proto / GraphQL | own name/number/type-reference check (no `protoc`, no graphql library): clean |

Nothing Rust was compiled. The existing bun SQLite tests were not run.

## Not covered

- SQLite Rust (`📸️snapshot/🦀️.rs`, `📏️cells`, `🗄️schema/🦀️.rs`): part of the snapshot crates, left to the Rust agent.
- Leaf descriptors `<leaf>/🔣️.json`, Rust, packages; `🚪️io` binary/text protocols and grammars; bridge; `KINDS`.
- SQLite test assets are stale: `🧫️fixtures/🧩️complete` (has `views.hidden`, lacks the new data), `📏️counts` (`tableCount`, `totalRows`, `ddlSha256`, per-table rows), and the TS test's 66-field assertion.
- Already missing before and still missing: `option_groups, design_options, worksets, element_options, element_worksets` in the GraphQL/proto artifact, snapshot and diff mirrors.

## What the Rust side has to match

- SQL column order is the insert order: new columns are appended to existing tables; `order` is the column `sort_order`; references end in `_key`; `bim_roof` gains `rise, break_run` after `break_height`.
- Wire omissions follow the Rust records as read at 20:36: `Project` new fields, `Dimension.kind` (Linear), `Stair.winders` (0) are optional; the TS SQLite codec stores the default and omits it again.
- `set-X` carries every record field (incl. `ScopeBox.building`, `Foundation.storey`), except `Spot.on/kind` and `DetailItem.on`; patches carry every record field.
- `x-semio-inverse-rows`: deletes 4096, pin/unpin 8191. Leaf descriptor `binaryTag`s should be the proto tags above.

## Open: fixtures against the wire (decide before writing fixture tests)

| Fixtures write | Existing codecs and these mirrors expect |
| --- | --- |
| assigned field `x` / `null` | `{"value": x}` (`Assigned`); a bare `null` decodes as untouched, although §0 says `null` clears |
| diff `{"Created": x}`, `"Deleted"`, `"Removed"` | `{"entry": "Created", "value": x}`, `{"entry": "Deleted"}` |
| vertex `{x, y, bulge}` | `{point: {x, y}, bulge}` |
| payload under `payload`, PascalCase name | fields inline, `mutation` in camelCase |
| 02 step 2 `MoveElements.delta` | `vector` |
| 20 sheet revision without `author` | `author` required |

## Scripts

`schema-mirrors-1223{,-model,-artifact,-diff,-mutations,-sqlite}.py` wrote the mirrors from `features1223-base`; the writer now refuses to overwrite later hand edits without `--force`. `-check.py`, `-idl.py`, `-fixtures.py`, `-rows.py`, `-roundtrip.mjs`, `-verify.sh` are the checks.
