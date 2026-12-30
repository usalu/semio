# DIN EN 16798 zone ventilation effectiveness (epsilon_V), end to end

Root R = `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798`, subtree S = `R/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Implemented
- Schema and twins (hand-maintained, din16798 `twin-dialect` projection is `off`; `repo schema twins generate` run after the renderer promotion reports no din16798 drift): snapshot, diff, aggregate mutation in JSON schema, TS, Rust, proto (snapshot 25/26, diff zone patch 23-30) and GraphQL.
- Rust model `ZoneDocument.ventilation_effectiveness` / `ventilation_effectiveness_reference`; four mutation leaves mounted through `mut-zones-evidence`, re-exported by `mut-zones`, in `Din16798Mutation` and `KINDS`; text and binary codecs (tags 60-63); edit rules; field meta (en/de).
- SQLite: tables `din16798_zone_effectiveness` and `din16798_zone_effectiveness_reference` appended (tables 17, 18; schema 19 tables), TS and Rust writer, reader, admission and bounds; contract fixture `🎛️semantic.json` and tests updated.
- Oracle (`S/🔮️oracles/🔣️.json`, Python `🌬️mutate-din16798-1`, feature file): four kinds, vectors, noop/absent outcomes. New fixtures for `🟰noop` and `⏸️absent`.
- Checks: ε_V wiring from `apply-din16798-ve04-checks.py` (zone, system capacity, annex `part_3::project_outdoor_air_at_diffusers_m3_h` / `recorded_project_outdoor_air`, comfort-vector test). Spec trace VE-29 added (VE-04 stays open); Python verifier clean, Rust twin identical.
- Fixtures: about 170 older din16798 wire fixtures re-spelled canonically (explicit nulls for the two zone fields) via the twin encoder; `change-vent-inspection-evidence/🟰noop` trimmed to the 20 schema members.
- Unrelated compile repairs found in the checks crate tests: `Default` derive on `MonthlyFanEvidence`, `duct_leakage_limit` import in `duct_leakage_tests`.

## Verdicts
- bun `wire-twins` + `mutation-aggregate` + `schema-sync`: 12333 tests, 0 fail (after fixtures; run files `🗑️generated/ventH-bun2.txt`, since deleted).
- bun label census, field-meta, schema-typecheck, edit/payload/insert bindings, inspector forms/admission, nested-edit, sparse-patch, operation-consistency: 43 pass.
- bun din16798 editor, demo-session and sqlite snapshot tests: 33 pass (sqlite 31).
- Rust: see the last section.

## Rust verification (not finished)
- `repo capacity run --memory=2048 --cpu=2 -- repo cargo --store=shared --configuration=prototype -- test -p ...din16798-{model,diff,mut-zones-evidence,mut-zones,mutations,io,checks}`.
- First compiled run (log deleted): model, diff, mutations, io and the mut crates compiled; the checks crate failed with a duplicate `recorded_project_outdoor_air` (my paste, removed) plus two older test-compile errors (fixed as listed above).
- The corrected run is still queued behind the capacity governor (about 2700 s waiting, "an earlier request has priority", pid 72266, log `🗑️generated/ventH-cargo3.txt`). No Rust test verdict yet; rerun the same command if it is gone. Delete that log when read.
- Known open: oracle feature prose still says "52 kinds"; Rust twin/oracle `kinds_catalog` agreement, SQLite Rust roundtrip test and the checks vector tests are unverified until the run completes.
