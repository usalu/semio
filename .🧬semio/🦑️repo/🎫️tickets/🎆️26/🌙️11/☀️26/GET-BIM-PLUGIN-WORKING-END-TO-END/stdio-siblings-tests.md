# stdio siblings: registered-surfaces tests

Seven stdio hub extensions (media, office, binary, mesh, image, cad, semio) had no tests (nextest "no tests to run"). Each got the same 3-test binary as `bim`, unprefixed (level `fundamental`). None was skipped: no file under the extensions folder was modified in the last 10 minutes.

## Files created (under `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/`)
For each of `🎵️media 💼️office 🔢️binary 🔺️mesh 🖼️image 🛠️cad 🧿️semio`: `<ext>/🧪️tests/🗂️registered-surfaces/🦀️.rs`

Tests: (1) `plugin().manifest.apps` (id + artifact kind/standard/subset) equals the committed `🧩️component/🔣️.json`; (2) every dialect has exactly `#editor` and `#viewer`; (3) hosted kinds (id, schema, owner `stdio`) equal the descriptor, and the descriptor activation kinds equal the set of kinds of registered apps. The descriptor is read at run time (CARGO_MANIFEST_DIR relative), never embedded (256 KB source bound).

## Files changed
For each ext: `<ext>/📦️packages/🦀️rust/Cargo.toml`: added `[dev-dependencies] serde_json = { workspace = true }` and `[[test]] name = "registered_surfaces"` pointing at the test file, inserted before `[package.metadata.semio.preparation]`.

## Unverified (nothing compiled)
- Public field access on `plugin.manifest.apps[*].dialect.*` and `hosted_artifact_kinds[*].{id,schema,owner}` copied from the bim test (which is itself uncompiled).
- Descriptor consistency was checked with Python only: all 7 descriptors have editor+viewer pairs per dialect, unique app ids, and the 3 field shapes used. Whether the committed descriptors are current with the code is not checked; a mismatch would be a real finding (regenerate via `repo run workspace:components -- describe <ext> ...`).
- Order of apps/hosted kinds in the assembly vs the descriptor is assumed equal (as in bim).
- The `Cargo.toml` files carry a generated-marker region (`# 🧩️ Composition Dependencies`); the `preparation` script might rewrite them, which could drop the added sections if it regenerates the whole file (the bim one survived this).
- Workspace lints (e.g. `expect`/`panic` denial in tests) not checked; bim's test uses the same constructs.
- Semio, office, image, cad have no extra semantic tests (e.g. round-trip); only registered-surfaces.
