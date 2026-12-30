# Architect compile review, 27 December

**Nothing was compiled, checked or run by cargo, rustc or repo.** All findings come from reading source, plus read-only scripts for Cargo manifests, paths, lock names, double mounts and `include_str!` targets.

`ANY` = `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any`; `W` = the program workspace.

## Fixed

| Where | What |
|---|---|
| `W/📦️packages/🦀️rust/Cargo.toml:40` | `semio-framework-value` was only a dev-dependency, but `🚪️io/🕸️hubs` uses it in the normal build. Moved to `[dependencies]`. |
| `W/📦️packages/🦀️rust/📜️script.ts:29` | `-p` list named the removed `…-tests-exchange` and lacked `areas-window`, `check-results`, `commands`, `diff`, `editor-catalog`, `validation`, `windows`. |
| `ANY/✏️editor/🧪️tests/🔬️unit/🦀️.rs:3` | Added `use super::*;`: the tests use private items and imports of the editor root (`ARCHITECT_WINDOW_RAW_BYTES`, `architect_window_emit`, `rename_register_item`, `set_space_text`). |
| same file `:712`, `:771` | `crate::editor::architect::checks_panel` is a private import; now `panels::checks as checks_panel`. |
| `ANY/✏️editor/🧪️tests/🔬️window-ownership/🦀️.rs:568` | `AddElement` literal lacked `kind`, `parent_id`, `area`. |
| `ANY/✏️editor/🎭️modes/✏️edit/🪟️windows/🧪️tests/🔬️unit/🦀️.rs:20,27,28` | Adjacency `render` calls lacked the locale; expected empty-state text updated. |
| same file `:98` | Removed two register tests that called the old `render` arity and expected the old block-list body. |
| `ANY/🧬️schema/💡️inferences/🔀️adjacency-and-validation/🦀️.rs` (3 types) | Removed `cfg_attr(test, serde…)`: the field types come from other crates and have no serde there, so the new crate's test build could not compile. |

## Checked, no defect found by reading

Workspace members, path dependencies, package names, cycles, lock entry names (program workspace), double-mounted files, crate source sizes (largest about 199 kB non-test), path lengths, new crate module mounts, `WindowConfigOwner` hook signatures, document store owner hooks, `window_measures`, command rows and extent matches, action registration with English and German labels, window id in layout, manifest, config registry and interactions.

## Suspected or not fixed

- **Certain by reading, older than this change:** component crates derive serde under `cfg(test)` only, and `cfg(test)` never reaches a dependency. The test build of `…-diff` fails for the same reason as the validation crate did (69 attributes), and the `…-catalog` test build deserializes `ProgramStakeholdersDelta`, which has no `Deserialize` when `diff` is a dependency. Other register crates likely behave the same. A real fix is a serde test feature across kernel, registers, snapshot and diff.
- `ANY/🧬️schema/📦️packages` compiles `🚪️io/📝️text/💡️inferences` outside `cfg(test)`; only its crate names were checked.
- Type inference, borrow checking and trait bounds in the new areas, spaces, checks and register code were judged by eye only. Macro-generated code (`app_commands!`, derives) was not expanded.
- Test assertions and fixture values were not evaluated.
- `bridge/Cargo.lock` and the program `Cargo.lock` hold the new crate names; full `--locked` resolution is unverified for the bridge.

## Framework defects

None found that blocks Architect.

## Serde across component crates (follow-up)

**Nothing was compiled.** Edits and a read-only source scan only.

Cause: `cfg_attr(test, …serde…)` never applies to a dependency. Convention taken from the Norm plugin (for example `…-norm-en1996-diff`): a non-default `test-support` feature.

- 14 crates that derive serde: `cfg_attr(any(test, feature = "test-support"), …)`, optional `serde`, `test-support = ["dep:serde", …]`. These are catalog, config, context-requirements, diff, inferences, mut-any, mutations, panels, presence, program-structure, registers, schema, tests, tests-2.
- Crates depending on them forward `…/test-support` (23 crates have the feature).
- Test builds enable it through `[dev-dependencies]` entries for direct Architect dependencies only, including in the root program crate, which has no feature of its own. No crate dev-depends on itself.
- Derives were kept: mutation, diff and report tests decode or re-encode typed values with `serde_json` as the independent oracle. No test changed.
- `Cargo.lock` is unchanged: every deriving crate already listed `serde` as a dev-dependency.

Unproven:

- That any test build now compiles. Serde derives that reach framework types may need framework features which a dependency's own dev-dependencies no longer switch on for it.
- That `serde` stays out of the normal build. This follows from resolver 2 and dev-only enabling; `cargo tree -e features,normal` has not been run.
- Pre-existing: `…-program-tests` dev-depends on `…-program-schema`, which depends on it, so its unit test build holds two instances of that crate. Any test there that mixes their types would not compile.
- The three `AdjacencyMatrix`/conflict types stay without serde: no test found that serialises them.
