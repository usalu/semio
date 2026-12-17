# 🧬️ Twin and Schema Drift Fix, 2026-12-14

Scope: `✏️s/🔌️plugins/📕️norm/🧪️tests/` files `🧪️wire-twins/🟦️.ts`, `🧪️wire-twins/🧬️drift/🟦️.ts`, `🧬️schema-sync/🟦️.ts`, `🧬️schema-typecheck/🟦️.ts`. Source: `BUN-SWEEP-2026-12-14.md`.

## Final results (bun run on the live tree)

| File | Result |
|---|---|
| wire-twins | 12233 pass, 0 fail (was 3002 of 11261 failing) |
| wire-twins/drift | 1 pass |
| schema-sync | 8 pass |
| schema-typecheck | 17 pass |
| also checked: din16798 sqlite snapshot tests (60), field-meta-choices (1) | pass |

`repo test-file` queued behind a cargo job on the memory-tight host, so verification used `repo tools exec --light bun -- test`.

## Causes and fixes

1. en1993 case mutations (7 leaves) were missing from the aggregate `🧬️mutations/🔣️.json` (694 of 701 `KINDS`). Added the branches at the `KINDS` position. Their 7 fixture `🔣️.mutation.json` used the internal `"mutation"` tag; rewrote to the externally tagged form of the aggregate.
2. en1993 238 snapshot fixtures lacked the required `cases`; appended `"cases": []`. en1993 root `🦀️.rs` spelled the `CaseRow` path by hand; added the `use` and regenerated.
3. en1998: 376 diff fixtures lacked `tankShellAssessments`; added empty deltas (before/after verified equal).
4. din18599 (projection off, twins hand-owned): backfilled required nullable members (`thermalBridgeCorrection`, patch members, `operatingMode`) and canonical order in 341 fixtures.
5. All fixtures that were admitted but not byte canonical were rewritten as `encode(twin(value))`, the test's own definition (key order, `8.0` vs `8`).
6. iso16757: snapshot JSON used `function_id` and `output_column`; Rust is `rename_all_fields = camelCase`. Schema and hand twin now `functionId` and `outputColumn`.
7. en1997: leaf `change-footing-interface` declared draft 2020-12 `$schema` (Ajv has no meta); now draft-07 like its siblings.
8. en1998 tank shell: JSON `enum` on `scope` and `quality` conflicted with Rust `String` (schema-sync mismatch) and `allof.test.ts` requires the snapshot to reject `unknown`. Snapshot and root now use `type: string` with a `pattern` of the members; the leaf `record-tank-shell-basis` is a plain string (a committed negative fixture needs the wire to admit `bogus`, Rust rejects it).
9. Generator bug: the TS twin renderer used `NormJson` without importing it (open-tank-shell-assessment twin). Fixed in `twin-projection/🟦️typescript/🟦️.ts` and the Rust port `🟦️typescript/🦀️.rs` (Rust port not rebuilt), then regenerated.
10. din16798 sqlite snapshot: `paths` was an evolving untyped array, so `kind` widened to `string`; typed it from `Din16798SqliteSnapshot` and narrowed `kind`.
11. Regenerated all drifted twins with the TS generator (`runTwins`, the one the tests use): 18 sync items and the 8 drifted TS twins.

## Caveats

- The installed `repo schema twins` binary is the Rust implementation and is stale against the TS generator (protobuf field numbering of en1997, `NormJson` import). It was used once early on and rewrote some protos; the TS generator then restored them. Use the TS `runTwins` until the binary is rebuilt.
- din18599, din16798, iso16757, din4108 and vdi3805 have `projection: off`; their twins are hand-maintained and the TS twin member order differs from schema order in places (snapshot `airTreatmentEvidence` before `automationClass`). Fixtures follow the twin order.
- Other agents edit the tank-shell and en1997 precautions features concurrently; results describe the live tree at the end of the run.

## Files changed

- Schemas and twins: en1993 `🧬️schema/🧬️mutations/🔣️.json` and `🦀️.rs`; en1998 root, snapshot and `record-tank-shell-basis` JSON; iso16757 snapshot JSON and `🟦️.ts`; en1997 `change-footing-interface` JSON; all regenerated twins (en1993, en1997, en1998 ts, proto, graphql, rs).
- din16798 `🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`.
- Generator: `🧰️framework/.../🧬️twin-projection/🟦️typescript/🟦️.ts` and `🦀️.rs`.
- Fixtures: en1993, en1998, din18599, din16798, iso16757 under `🧪️tests/🧫️fixtures/🧬️mutations/` (several hundred files).
