# Wall-only infiltration model slice

Status: detached, exact-preimage stage; not mounted. This slice must be coordinated with the engine and EnergyPlus codec slices because the new enum makes their exhaustive consumers interdependent. Existing claims remain held.

`wall-model-pin.json` pins the SHA-256 preimage of each of the 14 changed files. `wall-model-stage.ts` checks all preimages and replacement counts, parses changed JSON, and emits the scoped unified diff and pre/post hashes under `🗑️generated/wall-model/`. Patch SHA-256: `a9647851a7fc261c7b01677a62eb9c511a15004ca043eb63fc0f849000f2cb01`. No source files are copied to the ticket. Longest changed relative path is 172 UTF-16 units (232 UTF-8 bytes).

The stage covers snapshot and diff schemas and TypeScript mirrors, infiltration create/change-method schemas and mutation TypeScript mirror, the bilingual shared-rate label, SQLite table constraint and Rust/TypeScript mapping, SQLite enum cells, and editor panel/inspector handling. Its exact paths are in the pin and generated stage receipt. The new method is `PerExteriorWallArea`, sharing the existing magnitude; existing variants and their positions are preserved.

Wire representation is the appended ordinal 4, DSL tag `per-exterior-wall-area`, serde and SQLite name `PerExteriorWallArea`, and inspector selector `perExteriorWallArea`. This is source-derived from the existing scalar derive and reader; actual native byte encoding remains untested.

Validation:
- `wall-model.test.ts`: 3 neutral tests, 92 assertions (run 20270101T102254645Z-93743-v3c5hp). AJV checks the neutral fixture and staged schemas; independent Bun SQLite executes the staged DDL, round-trips the five methods and shared magnitude, and verifies false/true and invalid boolean constraints. The patch is independently applied in memory; tree-sitter parses the staged Rust and TypeScript.
- `wall-model-source.ts`: exact in-memory staged source boundary check (run 20270101T102118056Z-91907-myb7qx). Snapshot production/test: 146670/151131 bytes, 1553/1649 active lines. Infiltration mutation: 49203 bytes, 976 lines, 29 files. SQLite admission: 26386 bytes, 226 lines. Panels production/test: 166562/244716 bytes, 2425/3690 lines. Inspector: 45343 bytes, 725 lines. All checked boundaries passed; this does not include the separate engine or codec stages.
- Preimage and generated patch revalidation: run 20270101T102155788Z-92630-m9ui6x.

After explicit batch coordination only, the model slice can be applied with:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/wall-model-stage.ts --apply
```

The script verifies all preimages before writing and attempts rollback for failures. Its multi-file writes are not crash-atomic. It does not install the separately owned engine or codec changes. Keep the existing build boundary held until the entire coordinated batch is present; there is no independently safe last file. Native compilation, native Pack round-trip, and combined-source admission are still outstanding.

All five checked package manifests have no declared Cargo features (run 20270101T102615984Z-97913-13mlxn).
