# 📤️ Room in `semio-s-artifact-bim-model-bim`: the export commands become a crate (2026-12-23)

Nothing was compiled, no test ran. Live and `~/.frz` were not written.

## Apply order (repository root)

1. `entities-split-live-1223.patch`, `converge-1223e-0` … `-4` (`converge-1223e.md`)
2. `converge-1223e-lock-fix.patch`
3. `split-tests-1223-after-converge.patch` (rebased in place)
4. `room-bim-1223.patch`
5. Rows and lock entries: `registry-rows-1223.md`, last section and "Split of the over-limit test crates"

Use `patch -p1`. All of 1, 3, 4 and then 2 applied to a fresh copy of live without `.rej`.

## Sizes of `-bim` (bytes / files / lines; limits 262,144 / 32 / 4000)

| Tree | lib | testkit | test |
| --- | --- | --- | --- |
| live | 243,041 / 15 / 3,576 | 272,880 / 16 / 4,047 **over** | 288,204 / 22 / 4,288 **over** |
| `~/.frz/features1223` | 166,135 / 8 / 2,021 | 195,447 / 9 / 2,483 | 210,771 / 15 / 2,724 |
| live + chain | 248,465 / 15 / 3,627 | 281,399 / 16 / 4,138 **over** | 296,723 / 22 / 4,379 **over** |
| + test split | 246,995 / 15 / 3,598 | 260,919 / 16 / 3,821 | 261,295 / 17 / 3,830 |
| + room patch | 160,146 / 8 / 1,963 | 174,070 / 9 / 2,186 | **174,446 / 10 / 2,195** |
| free after | 39 % / 75 % / 51 % | 34 % / 72 % / 45 % | 33 % / 69 % / 45 % |
| `export-commands` (new) | 93,860 / 11 / 1,774 | same | same |

## The move

`analyse-model`, `import-model`, `export-model` (with gbXML), `export-schedule-csv` and `export-sheets` move to the library `semio-s-artifact-bim-model-export-commands` (`✏️editor/🎮️commands/📤️export-model/📦️packages/🦀️rust`). Source files stay where they are.

- The jobs are generic over the editor (`ExportHost`, `ExportCommands` in `📤️export-model/🎯️host`); `-bim` implements the trait for `BimCommand` and names each job as an alias, so **no consumer path and no test changes**.
- `checked()` and `download()` move to `📤️export-model/📡️scope`; `refresh_scope` re-exports them.
- No cycle: the new crate does not depend on `-bim`. `-bim` keeps its manifest dependencies (none removed).

## Rebase of the test split

`split-tests-1223-after-converge.patch` had one rejected hunk and two gaps on this chain:

- the `testkit` line of the `-bim` manifest keeps `commands-core/testkit` and gains `dep:…-fixture`;
- the optional `fixture` dependency under `[dependencies]` was missing (only the dev-dependency was there);
- `editor-tests` and `examples-tests` gain `commands-core`.

After it no BIM crate is over a limit in any configuration.

## Test names

2617 `#[test]`/`#[async_test]` functions on live + chain, after the split and after the room patch: none lost, none added (`split-tests-1223-names.ts`; macro-generated tests are not seen; `::component::` is normalised).

## Collisions with `~/.frz/features1223`

The features copy already has this split (same crate, folder, trait and file names), so the shape does not collide. To merge there:

| File | Keep |
| --- | --- |
| the five command files | its changes (names, locale, notices) and the chain's (underlay pictures in `export-sheets`) |
| `export-commands/Cargo.toml` | union: its `quantities`, this `underlay-commands` |
| `📡️scope/🦀️.rs` | this `checked()` (it includes the plan window), so `windows::{plan, schedule}` |
| `-bim` mirror, `🦀️.rs`, `refresh_scope` | the export hunks are the same text |

## Static checks

No normal-dependency cycle among 284 BIM packages; BIM path dependencies exist; `testkit` entries name declared dependencies; every `semio_*::` path of the new crates is declared (`semio_plugin_decl_media` comes through a `use` of `semio_plugin`). Longest new source path: 152 characters below the repository root.

## Unverified

Compilation, tests, lints (unused imports or dependencies), wasm32 sizes, and every lock entry.

## Room after the feature session's additions (`bim-crate-additions-1223.md`)

Its growth is `manifest` +1,612 B / +7 lines, `args-bridge` +2,274 / +17, `play-app` +1,499 / +6, `✏️editor/🦀️.rs` +4,669 / +64, no new source file: +10,054 B / +94 lines. Added in full on top of the room patch (an upper bound: the `ExportCommands` accessors it counts are already in this patch):

| `-bim` | lib | testkit | test |
| --- | --- | --- | --- |
| room patch (bytes / files / lines) | 160,146 / 8 / 1,963 | 174,070 / 9 / 2,186 | 174,446 / 10 / 2,195 |
| plus additions | 170,200 / 8 / 2,057 | 184,124 / 9 / 2,280 | 184,500 / 10 / 2,289 |
| free | 35 % / 75 % / 49 % | 30 % / 72 % / 43 % | 30 % / 69 % / 43 % |
| `~/.frz/features1223-r1` measured | 169,218 / 8 / 2,021 | 178,658 / 9 / 2,165 | 179,034 / 10 / 2,174 |

The first row is the same with the `wasm32-wasip2` `cfg` the feature session used.

**Manifest:** the `-bim` manifest of `~/.frz/features1223-r1` and of this chain name the same `-fixture`, `-export-commands` and `-commands-core` rows and the same `testkit` entries. Where a merge sees both, keep one copy of each row (Cargo refuses a duplicate key). No patch changed for this.
