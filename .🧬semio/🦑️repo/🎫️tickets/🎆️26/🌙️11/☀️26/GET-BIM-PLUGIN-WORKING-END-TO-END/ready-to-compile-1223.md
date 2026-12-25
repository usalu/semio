# 🧰️ `~/.frz/features1223-r1` ready for its first compile (2026-12-23)

Nothing was compiled and no Rust or TypeScript test ran. Live and git were not changed. The previous copy is `~/.frz/features1223-r1.old`.

## To compile it
1. Apply to live: `entities-split-live-1223.patch`, `converge-1223e-0…4`, `split-tests-1223-after-converge.patch`, `room-bim-1223.patch` (`patch -p1`), or take the copy's plugin folder, which already contains them, **plus `converge-1223e-0-prerequisites.patch`**, whose files are outside the plugin.
2. Put the copy's `✏️s/🔌️plugins/🏙️bim` in place. `📋️build-owners.json` in the copy is the live file plus 84 rows.
3. Run the repo lock stage for `🌎️hub` and `✏️s` (last section of `registry-rows-1223.md`).

## How the copy was rebased
- The chain applied to a scratch clone of the live plugin with no reject (old `converge-1223e-4` never applied; current file used).
- Three-way merge with `rebase-features-1223.py`: base `~/.frz/features1223-theirs`, ours the previous copy, theirs the chain clone. 25 conflicts, resolved.
- `commands-core`: same mounts on both sides; manifests united. `layout-tests` and the slimmer `incremental-tests` taken from the chain. `export-commands`: one of each row (duplicate manifest rows removed in 9 manifests).
- `underlays` is mounted in `entities-core` (chain), no longer in `entities`; `macros` there has `#[macro_use]`.
- The features' removal of the `cursor-keys` commands and `nudge`/`place` stays.
- Model workspace members sorted.

## IFC 2x3 georeference (added)
- `ePSet_ProjectedCRS` / `ePSet_MapConversion` are read from `IfcProject` first, `IfcSite` as fallback (an IFC4 `IfcMapConversion` still wins), and written on `IfcProject`.
- Fixture `🧪️tests/🧫️fixtures/🏗️ifc/🌍️georeference` (project, site, both), oracle `🧪️tests/🌍️georeference/🐍️.py`, Rust test in the import crate. The oracle ran with IfcOpenShell 0.8.4: 3 cases, 0 problems (schema rules and `ifcopenshell.util.geolocation`). The Rust test has not run.

## Locks (by hand)
| Lock | Added | Changed | Dangling / unsorted |
| --- | --- | --- | --- |
| model | 75 packages | 32 | none |
| bridge | 65 BIM packages, `semio-framework-3d-brep-vector`, `-number`, `-3d-brep-polynomial` | 19 | none |

`lockcheck.py` reports no differing BIM package in the model lock. The 25 packages it still lists are framework crates, as many as on the live model lock: drift that is not from this work. In the bridge lock it also reports optional BIM dependencies no feature activates there.

## Checks
| Check | Result |
| --- | --- |
| Membership (`membership-check.ts`, overlay root) | no finding in the BIM plugin; 8 findings elsewhere in the live tree |
| Sizes (`source-closure-overlay-1223.ts`) | 1193 packages, 2404 closures, 0 failures |
| Sizes of every BIM crate (`source-closure-all-bim-1223.ts`) | 1204 packages, 2426 closures, 0 failures; close to a limit: `dispatch-context` (3860 of 4000 lines) |
| `rustfmt --check` parse, 800 `.rs` differing from live | 0 errors |
| TOML parse, 348 manifests and 2 locks | 0 errors |
| JSON parse, 9700 files | 0 errors |
| Path dependencies, features, cycles, mounts, `include_str!`, declared crates | no finding (`semio_format` and `semio_plugin_decl_media` are reached through imports) |
| Conflict markers, `.rej`, `.orig` | none |
| Longest path | 225 characters with the repository root |

## Open
Compile, tests and lints (unused dependencies are likely where manifests were united, above all `commands-core`); wasm sizes.

## Combined tree `~/.frz/ccx` (2026-12-23, late)

Ready (nothing compiled; no cargo, git or live source change):
- Clone of `~/.frz/ccl`; BIM plugin and `📋️build-owners.json` (ccl + 84 rows) from `features1223-r1`; the model `node_modules` link kept.
- Nothing to carry over: the chain applied cleanly to ccl's plugin and matches the 22:19 chain clone; ccl's plugin equalled live when compared. No second rebase.
- `converge-1223e-0-prerequisites.patch` applied. The chain, split-tests and room patches touch nothing outside the plugin.
- `semio-framework-deflate` edge of `semio-s-artifact-stdio-pdf-mut-family-11` added to the `✏️s`, `🌎️hub` and model locks.
- Renewed from live: 13 files (energy `Cargo.toml`s and `solid-edges/🦀️.rs`). The `🧊️world` window `Cargo.toml` already matched live.
- Static: 348 manifests and 4 locks parse, no duplicate lock packages, no conflict markers, 800 `.rs` pass the `rustfmt` parse, longest path 225.

Open:
- Membership and size checks were not re-run on `ccx` (they passed on `features1223-r1`).
- Only the energy `Cargo.toml`s were renewed, not energy sources changed after the snapshot.
- `✏️s` and `🌎️hub` locks are still stale for BIM. The model-workspace check does not need them. For live: `repo stage lock <stage> --stale` on the stage that carries these manifests (MCP `stage_lock`), then `repo land`.
- `.taken.json` records only the renewed files, not the plugin replacement; do not run `take` on `ccx` (it would overwrite it).
- While preparing, this session overwrote and removed a pre-existing scratch folder `/private/tmp/claude-501/s/998765731309/scratchpad/chain` (a temporary plugin clone).

Next command, from the ticket folder:

    SNAPSHOT=$HOME/.frz/ccx sh converge-check-snapshot.sh
