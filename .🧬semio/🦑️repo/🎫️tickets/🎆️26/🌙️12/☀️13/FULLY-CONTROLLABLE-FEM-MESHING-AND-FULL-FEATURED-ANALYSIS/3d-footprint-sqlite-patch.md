# SQLite Patch Chunk

`🌐️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`, both authored vertex rows:

```diff
- id INTEGER PRIMARY KEY, solid_id INTEGER NOT NULL REFERENCES fem3d_solid(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x REAL, y REAL,
+ id INTEGER PRIMARY KEY, solid_id INTEGER NOT NULL REFERENCES fem3d_solid(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x REAL, y REAL, authored_id TEXT NOT NULL,
```

Apply the same insertion to `fem3d_hole_vertex` after `y`, retaining `hole_id` and all IEEE sidecars. Keep the existing `POINT` indices `3,4` and replace both `entities(..., 5, POINT, ...)` row widths by `6`. The exact proposed DDL and all acceptance states execute in the independent `fem3d-footprint-identity-acceptance.ts` oracle.

The Rust reader must replace `points(rows, parent, c)` with a paired `points_and_ids(rows, parent, c)` that calls `ordered` once and, per row, obtains `real(row,3,c)`, `real(row,4,c)`, and `text(row,5,c)` under the same retained work. Insert the outer pair as index zero then push a pair for every hole row, including empty holes. After reconstruction and before native receiving transfer, reject ring width and per-solid identity duplication through the funded original identity owner. Both Rust `insert_float` loops must zip exact IDs with points after explicit shape validation and write `Cell::Text(id)` following y; the writer must reject unequal lengths instead of truncating zip. Do not copy or reinterpret the numeric sidecars.

The TypeScript `Fem3dSqliteSnapshot` adapter must make `footprintVertexIds` required, call the same complete shape/identity check before writer loops, pass the row identity after y, decode ordered rows into paired coordinates/IDs, preserve empty opening rows and reject cross-ring duplicates. Update actual SQLite roundtrip and malformed graph fixtures (including duplicate IDs across tables and missing ID) in both languages; the public binary/text codec test uses the same canonical field and compares the entire solid.
