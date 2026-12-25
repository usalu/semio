# ✂️ Split of `semio-s-artifact-bim-model-bim`: carve `-export-commands`

Plan only. Nothing was compiled. `A` = BIM `🪆️subsets/✳️any`, `E` = `A/✏️editor`, `C` = `E/🎮️commands`.

## Sizes, measured with the real closure reader

`readRustSourceClosureV1` + `rustSourceCountsV1` (the functions behind `source.boundary-exceeded`; limits 262,144 B, 32 files), run with node over the host `rustc --print cfg`. Embedded files are counted separately.

| `-bim` cfg | live | 1223e | after split (est.) | after split + underlays (worst) |
|---|---|---|---|---|
| lib | 241,712 (15 files) | 239,333 | ~155 K | ~169 K |
| `feature="testkit"` | 271,551 (16) | 272,267 | ~185 K | ~199 K |
| `test` | 286,875 (22) | 287,591 | ~200 K | ~214 K (48 K headroom) |

The quoted ~279,700 was not reproduced; the tree moves under us. The plan holds for it too.

**What underlays add to `-bim`.** Net 1223e minus live is only +716 B, because live has `import-model` and a larger `export-model` that 1223e lacks. Gross added lines in 1223e against live: `🦀️.rs` 2,395, manifest 3,745, args-bridge 1,275, play-app 2,718, refresh-scope 631, fixture 3,492, total **14,256** (upper bound). The 2,603 in export-sheets leaves `-bim` with this split. The underlay commands already live in their own crate (`-underlay-commands`).

## New crate

- Package `semio-s-artifact-bim-model-export-commands` (same naming as 1223e's `-underlay-commands`).
- Root `C/📤️export-model/📦️packages/🦀️rust/`: `Cargo.toml`, `🦀️.rs`, `🪞️mirror/🦀️.rs`. About 130 characters from the repo root.
- Size ~89.5 K in 11 files (~92 K with underlays).

**No source file moves on disk.** Only the mounts change, so the 1223e edits to `export-model` and `export-sheets` land on the same paths.

| mounted in the new crate instead of `-bim` | bytes |
|---|---|
| `C/📤️export-model/🦀️.rs` | 26,313 |
| `C/📤️export-model/🌿️gbxml/🦀️.rs` | 11,560 |
| `C/📄️export-sheets/🦀️.rs` | 15,868 |
| `C/📊️export-schedule-csv/🦀️.rs` | 7,984 |
| `C/📊️export-schedule-csv/🧵️.rs` | 15,210 |
| `C/🔎️analyse-model/🦀️.rs` | 5,498 |
| `C/📥️import-model/🦀️.rs` | 3,265 |

Two new small files:

1. `C/📤️export-model/📡️scope/🦀️.rs`: `checked()` and `download()`, cut out of `E/🖥️play-app/🔄️refresh-scope/🦀️.rs`. Mounted as `editor::bim::refresh_scope` in the new crate, so the moved files keep their paths. `refresh-scope` then does `pub use semio_s_artifact_bim_model_export_commands::editor::bim::refresh_scope::{checked, download};`.
2. `C/📤️export-model/🎯️host/🦀️.rs`: the trait that removes the upward dependency.

```rust
pub trait ExportCommands {
    fn command_tool_id(&self) -> &'static str;
    fn export_model(&self) -> Option<&ExportModel>;
    fn export_sheets(&self) -> Option<&ExportSheets>;
    fn export_schedule_csv(&self) -> Option<&ExportScheduleCsv>;
    fn analyse_model(&self) -> Option<&AnalyseModel>;
}
```

## The one real code change

The `Work` types implement `ArtifactCommandWork<EditorApp<BimModelApp>>`, and `BimModelApp` and `BimCommand` stay in `-bim`. In the five files with those impls (export-model, gbxml, export-sheets, `🧵️.rs`, analyse-model):

- Drop `use crate::editor::bim::{BimCommand, BimModelApp};` and `type App = …`.
- Make each impl generic: `impl<A> ArtifactCommandWork<EditorApp<A>> for ModelExportWork where A: ArtifactEditor<Snapshot = ModelSnapshot, Mutation = ModelMutation, Config = BimConfig, ConfigMutation = BimConfigMutation, Draft = NoDraft, DraftMutation = NoDraftMutation>, A::Command: ExportCommands`. Add `Presence`/`Transient` bindings only if the compiler asks.
- `let BimCommand::ExportModel(p) = input.command else` becomes `let Some(p) = input.command.export_model() else`.
- `matches!(input.command, BimCommand::X(..))` becomes `input.command.x().is_some()`.
- `command.command_id()` becomes `command.command_tool_id()`.

In `-bim`, `E/🦀️.rs` gains `impl ExportCommands for BimCommand` (~0.7 K) after `bim_command_table!(command_enum);`. The `Box::new(…Work::new(..))` sites in play-app infer `A` and do not change.

## Wiring

**`-bim` mirror** (`E/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`): delete the `pub mod export_schedule_csv`, `analyse_model`, `import_model`, `export_model` and `export_sheets` mounts. In `editor::bim::commands` add:

```rust
pub use semio_s_artifact_bim_model_export_commands::editor::bim::commands::{analyse_model, export_model, export_schedule_csv, export_sheets, import_model};
```

So every `crate::editor::bim::commands::…` use in `E/🦀️.rs`, play-app, manifest, io-and-retained-commands, and every external `semio_s_artifact_bim_model_bim::…` test import stays unchanged. The command tests are mounted by the families tests crate through `-bim`.

**New lib root:** the same `extern crate` lines as `-bim` (`dsl`, `protocol`, `store`, `schema`, `value_derive`) and the mirror mount.

**New mirror:** `editor::bim::commands::{the five modules}` with the `#[path]` mounts taken from the old mirror, `editor::bim::refresh_scope` (the scope file), and the host trait re-exported at `editor::bim`.

**`Cargo.toml` of the new crate:** header as in `-move-storey` (`workspace = "../../../../../../../../.."`); relative paths as in the `-bim` manifest, two directory levels deeper.

- Semio BIM crates: `dispatch-context`, `kit`, `gestures`, `coordination`, `tests`, `tests-5`, `snapshot`, `schema`, `mut-any-190`, `inferences`, `io`, `ifc`, `sheets`, `incremental-tests`, `svg`, `examples`, `family-tests`, `authored`.
- Stdio: `semio-s-artifact-stdio-contract`.
- Framework: `semio-framework`, `-async`, `-job`, `-value`, `-value-derive`, `-dsl-record`, `-dsl-record-derive`, `-io-base64`, `semio-framework-schema`, `semio-os-kernel`, `semio-plugin`, `semio-ui-locale`.
- Possibly `semio-framework-pack(-json)` for the `DslRecord`/`ToValue` derive expansions; copy from `-shell` if the check asks.
- `[features] testkit`: forward `/testkit` for every BIM dependency above that declares it, plus `semio-plugin/artifact-app-testing`.
- No dev-dependencies and no own tests.

**Pre-existing defect, check first:** `export-model` calls `…model_authored::…::export_bcf` in lib code, but `-bim` lists `-authored` only under `[dev-dependencies]`. The new crate must list it under `[dependencies]`.

**Add the dependency** (plain entry, `testkit` feature forward, and `testkit` dev-dependency where the file has one):

- `E/📦️packages/🦀️rust/Cargo.toml`
- `A/../../📦️packages/🦀️rust/Cargo.toml` (the `🔖️1` aggregator, which lists `-shell` and `-move-storey` this way)

**Member lists:**

- `🏢️model/📦️packages/🦀️rust/📜️script.ts`: add the name to the `packages` array (line 58).
- `📋️build-owners.json`: add the `name`/`root`/`manifest` row, or regenerate it with its repo command.
- `Cargo.lock`: refreshed by the build.
- Root `Cargo.toml`: no change. `🏅️standards/**` crates join through path dependencies, as `-shell` does.

## Visibility

None needed. The `Work` types and their `new` functions are already `pub`. `close_export_writer` stays `pub(crate)`, and both of its users move together. `refresh_scope::{checked, download}` stay `pub`.

## Cycle check

Every dependency of the new crate is already below `-bim`. None of the moved files needs `-bim` once the generic impls and the scope file are in. `checked()` reads body keys from `kit`, `dispatch-context`, `gestures` and `coordination`, all below. Result: `-bim` → `-export-commands` → existing leaves. Acyclic.

## Carry-over from 1223e

- Apply its `export-sheets`/`export-model` hunks to the same files. The only likely conflicts are the `use` lines and impl headers changed above.
- Its mirror hunk must not bring the `export_sheets` or `export_model` mounts back into `-bim`.
- Any crate those hunks newly need goes into the `-export-commands` manifest, not only `-bim`.

## Unverified

- After-split sizes are arithmetic on measured file sizes, not a re-run of the reader.
- The dependency list comes from paths named in the moved files; derive expansions may need one or two more.
- That `-bim` lib does not build today because of `-authored` is read from the manifest, not compiled.
