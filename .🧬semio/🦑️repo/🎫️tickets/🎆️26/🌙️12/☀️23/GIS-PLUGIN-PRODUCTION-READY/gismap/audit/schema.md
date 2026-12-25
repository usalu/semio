# 📐 GIS map schema audit — mutations, inverses, diff, inferences (read-only)

Scope: `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/` (called **S/** below) and `…/💡️inference/` in the gismap artifact. No source file was modified; no build, test or git-modifying command was run.

Method: read the mutation schema in JSON, GraphQL, proto and TS; read the Rust leaves for create/delete/replace/reorder/set/remove (diff + inverse); read the feature model, the inference schema in all four languages, the bounds inference, the inference service, and the inference presentation. Counts were checked with `find`/`python3`.

## Verified facts

- 18 mutation leaves under `S/🧬️mutations/`. Each has `🔺️diff`, `↩️inverse`, `🧪️tests`, `🧬️schema/🔣️.json`. All 18 `payloadSchema` paths resolve and 18 fixture dirs exist under `🧪️tests/🧫️fixtures/🧬️mutations/`.
- Top-level `🔣️.json` `$ref`s match the leaves' `$id`s. Consistent.
- The `create-position` fixture test asserts the *applied* outcome only. I did not find a rejection-path fixture (duplicate-id, target-missing) in the fixture I read.
- `MapFeature.data` is an untyped `DslValue` (`S/📍️feature/🦀️.rs:16-21`). Nothing in the mutation path validates geometry.
- Only `create-*` checks duplicate ids (`🆕create-position/🔺️diff`, `🛣️create-route/🔺️diff`, `🌐create-region/🔺️diff`).
- No code anywhere in gismap rejects invalid coordinates, too few vertices, or empty ids. Grep for `vertices|coordinates|latitude` hits only I/O, tiles and inference files.
- No length or area is computed anywhere.

## Ranked gaps

| # | Sev | Gap | Evidence (file:line) | Suggested fix |
|---|-----|-----|----------------------|---------------|
| 1 | **High** | No geometry validation on any create/replace mutation: non-finite or out-of-range lon/lat, routes with <2 points, regions with a ring of <4 or unclosed, all accepted. | `S/📍️feature/🦀️.rs:16-21` (untyped `data`); `S/🛣️create-route/🔺️diff/🦀️.rs` (duplicate check only); `🌐create-region/🔺️diff`, `♻️replace-route-data/🔺️diff`, `🔁replace-position-data/🔺️diff` | Introduce typed geometry (Point/LineString/Polygon with lon ∈ [-180,180], lat ∈ [-90,90], finite, min vertex counts, closed ring) in schema-first JSON; validate in `diff()` and return `MutationOutcome::fatal("mutation.invalid-geometry", …)`. Add rejection fixtures. |
| 2 | **High** | GraphQL and proto mutation schemas do not contain the 18 mutation variants. They declare only `positions/routes/regions` collections. Parity with JSON/TS/Rust fails. | `S/🔗️.graphql` lines 3-12; `S/🛰️.proto` lines 6-18 (`GisMapMutation` has 3 fields, no variants, no `index`/`toIndex`, no `before`, no `feature`/`key`/`value`) | Generate the mutation union in GraphQL and proto from the same kind list (`KINDS` in `S/🧬️mutations/🦀️.rs`), with one message per payload. |
| 3 | **High** | Proto/GraphQL field-name mismatch for feature data: proto `data_json: string`, GraphQL `data: String!`, JSON/TS/Rust `data` (structured value). Wire-shape disagreement. | `S/🛰️.proto:17` (`string data_json = 2;`) vs `S/🔗️.graphql:11` (`data: String!`) vs `S/🧬️mutations/🟦️.ts:26` (`newData: Record<string, unknown>`) | Pick one: `data` as typed value everywhere, or `data_json` everywhere. Make proto/GraphQL carry the same name and the same type. |
| 4 | **Medium** | TS payload type for `newData` is narrower than the Rust and JSON contracts. Rust is `DslValue` (any value), JSON says "any JSON value", TS says `Record<string, unknown>`. | Rust: `🔁replace-position-data/🦀️.rs:24`, `♻️replace-route-data/🦀️.rs:24`, `🔄replace-region-data/🦀️.rs:24` (`pub new_data: DslValue`). JSON: `🔁replace-position-data/🧬️schema/🔣️.json` `newData` "any JSON value". TS: `S/🧬️mutations/🟦️.ts:24-26`, `:49-50`, `:70-72` | Make TS `newData: unknown` (or a typed geometry type after gap 1). |
| 5 | **Medium** | `create-*` silently clamps an out-of-range `index` (`payload.index.min(len)`), so the applied position differs from the requested index. Undo still works (inverse deletes by id), but the caller is not told. | `S/🆕create-position/🔺️diff/🦀️.rs` (`let index = payload.index.min(base.positions.len());`); same in `🌐create-region/🔺️diff`, `🛣️create-route/🔺️diff`; `🧬️mutations/…/🛣️create-route/🔺️diff`; inferences `🦀️.rs:107` | Reject `index > len` with `mutation.index-out-of-range` fatal outcome. |
| 6 | **Medium** | Empty ids are accepted on create (`""`), no check. | `S/🆕create-position/🔺️diff/🦀️.rs` (only `duplicate-id` check); same in create-route and create-region | Add `mutation.invalid-id` fatal for empty or whitespace-only ids; fixture for it. |
| 7 | **Medium** | Inverse for `set-*`/`remove-*-property` on a missing target returns `Ok(Vec::new())` silently, while the diff for the same payload returns `mutation.target-missing` error. An inverse of a rejected mutation is a silent no-op. | `S/📌set-position-property/↩️inverse/🦀️.rs` (`let Some(entries) … else { return Ok(Vec::new()); }`); `…/🔪remove-route-property/↩️inverse/`, `…/🧨remove-region-property/↩️inverse/`, `…/🧲remove-position-property/↩️inverse/` | Return `ValueError` (target-missing) so undo fails loudly instead of silently doing nothing. |
| 8 | **Medium** | Bounds inference counts any `[number, number]` pair in any field as a coordinate. A `size: [w, h]` property becomes a point. 3-element `[lon, lat, alt]` coordinates are silently dropped (the array falls through to recursion and its numbers are ignored). | `S/💡️inferences/📦bounds/🦀️.rs:42-51` (`if let [a, b] = items.as_slice()` only; no 3-element branch); `:33-37` (object `lon`/`lat` only) | Make the scan schema-driven: read only typed geometry fields (after gap 1). At minimum, accept `[lon, lat, *]` and document the rule. |
| 9 | **Medium** | No antimeridian handling. Bounds are plain min/max, so a route or region crossing ±180° yields a world-spanning box. | `S/💡️inferences/📦bounds/🦀️.rs:67-72` (`include_point`), `:74-81` (`lon_lat_bounds`). Unit tests only cover empty map and positions/routes/regions contribution (`🧪️tests/🔬️unit/🦀️.rs`: `empty_snapshot_has_no_bounds`, `positions_routes_and_regions_all_contribute_points`). | Return either a split bbox (two boxes), or a flag `crossesAntimeridian`. Add a test with a route crossing 180°. |
| 10 | **Medium** | No lengths or areas are inferred. `GisMapInference` has only counts and bounds. | `S/💡️inferences/🦀️.rs:25-34` (fields: `position_count`, `route_count`, `region_count`, `bounds`) | Add derived length (routes, geodesic, documented) and area (regions, spherical) fields, with schema in all four languages. |
| 11 | **Medium** | Degenerate bounds accepted. A single position yields a zero-area ring, because the proposal only checks `min <= max`. | `S/💡️inferences/🦀️.rs:76-85` (`bounds.lon_min > bounds.lon_max` checks, no area check); `:86-88` (ring built from the degenerate box) | Reject zero-area boxes with `GisMapProposalError::Bounds`, or allow only when a minimum extent is set. |
| 12 | **Medium** | Range validation is inconsistent across languages. Rust rejects lon outside ±180 and lat outside ±90 (`🦀️.rs:76-80`) and TS checks ±180 (`💡️inference/🧬️schema/🟦️.ts:430`). The JSON `GisMapBounds` and TS `parseGisMapBounds` have no range constraint (only finiteness in the guard). | JSON: `S/💡️inferences/🔣️.json` `$defs.GisMapBounds` (no `minimum`/`maximum`); TS: `S/💡️inferences/🟦️.ts` `parseGisMapBounds` | Add `minimum: -180/180`, `-90/90` to JSON; add the same checks to `parseGisMapBounds`. |
| 13 | **Medium** | Two bounds code paths: `impl Inference` (`🦀️.rs:155`) uses unbounded `all_lon_lat_pairs` (allocates a Vec of all points), and the service uses `controlled_lon_lat_bounds` with budgets (`🧠️inference-service/🦀️.rs:77-90`). Results match, but the unbounded one is not budgeted. | `S/💡️inferences/🦀️.rs:155`; `S/💡️inferences/📦bounds/🦀️.rs:84-90`; `🧠️inference-service/🦀️.rs:77` | Remove the unbounded path from `impl Inference`; route everything through the controlled scan. |
| 14 | **Medium (UX)** | Derived inference (counts, bounds) is not shown in any UI. The only UI is the inference-port panel, which shows a proposal preview (`ring[0]`/`ring[2]` lon/lat extremes) and an SVG overlay. No consumer of `positionCount`, `routeCount`, `regionCount` or `bounds` exists outside schema and service. | `💡️inference/🪟️presentation/🟦️.tsx` (`<dl data-semio-inference-preview>` shows only the proposal ring); grep for `positionCount|regionCount|bounds` finds no UI hits (only schema, `🧠️inference-service/🦀️.rs:90`) | Render counts and bounds in the inspection panel (`S/✏️editor/📌️panels/🔍️inspection/🦀️.rs`) and in a viewer summary; add a presentation test. |
| 15 | **Low** | `expect(...)` in production path (`infallible` coordinate collection). | `S/💡️inferences/📦bounds/🦀️.rs:26` | Make the scan return `Vec` directly (no `Result`) and drop the `expect`. |
| 16 | **Low** | Inverse for `delete-route` re-indexes `base.routes[index]` after a `position()` search. Safe today because both lookups use the same base, but it is an unchecked index. | `S/✂️delete-route/↩️inverse/🦀️.rs:16` | Use `base.routes.get(index).ok_or(...)?.clone()`. |
| 17 | **Low / Not verified** | Apply path (`apply_gis_map_mutation`, `GisMapDiff::apply`) was not read. "Apply errors instead of panics" is therefore not verified. `replace-*`/`set-*` use safe `find` and `position`; `apply_property_edit` indexes only after `position()` returns `Some`. | `S/📍️feature/🦀️.rs:67-80` (safe); `S/📝️text` apply not read | Read `🚪️io/📝️text/🦀️.rs` and `🧬️schema/🔺️diff/🦀️.rs` for `unwrap`/index panics in a follow-up. |

## Per-mutation status (validation / inverse / fixture)

| Mutation | Dup-id check | Missing-id check | Index check | Geometry check | Inverse | Fixture |
|----------|--------------|------------------|-------------|----------------|---------|---------|
| create-position / create-route / create-region | yes (fatal) | no | clamps (gap 5) | no (gap 1) | delete by payload id, correct | yes (applied only seen) |
| delete-position / delete-route / delete-region | n/a | `target-missing` error in diff | n/a | n/a | re-create from `base[index]`, correct | yes |
| replace-*-data | n/a | `target-missing` error | n/a | no (gap 1) | restore previous `data`, correct | yes |
| reorder-* | n/a | `target-missing` (verify) | range not verified | n/a | reverse move | yes |
| set-*-property | n/a | `target-missing` error, `invariant` error for non-object payload, no-op warning | n/a | n/a | key absent → remove, else restore value. Missing target → silent empty (gap 7) | yes |
| remove-*-property | n/a | target-missing (verify) | n/a | n/a | restores value and `before` key | yes |

"verify" = I read the diff for create/set but did not open every replace/reorder/remove diff file. Those statuses are not verified line by line.

## Recommended order

1. Typed geometry schema, validated in `diff()` (gaps 1, 4, 6, 8, 11, 12).
2. Make the three schema languages carry the same mutation vocabulary and field names (gaps 2, 3).
3. Remove silent successes: index clamp, silent inverse no-op (gaps 5, 7).
4. Inferences: antimeridian, lengths and areas, one controlled path, UI display (gaps 9, 10, 13, 14).
5. Add rejection-path fixtures per mutation (duplicate, missing, out-of-range, invalid geometry).
