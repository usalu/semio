# ✂️ Splitting the oversized crates of the GIS browser build

**Nothing here was compiled, and nothing was landed.** No Cargo command ran. Five splits are staged in `stage/` (71 files: 44 changed, 27 new). After them, no crate in the GIS browser build is over a source limit, measured with the build's own rule. Compile errors are still possible.

## Which crates were really over

The rule (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source`) limits three things per crate: 262144 source bytes, 32 files and **4000 active lines**. Four of the five crates break the line limit, which a byte counter does not show. The sizes below are for wasm32 with the features the GIS build uses.

| Crate | Before (bytes / lines) | After | New crate below it | New crate's size |
|---|---|---|---|---|
| `semio-renderer-wgpu-icon-export` | 197612 / **4556** | 73919 / 1634 | `semio-renderer-wgpu-icon-drawing` | 124753 / 2940 |
| `semio-renderer-wgpu-scene-state` | 249454 / **4511** | 139903 / 3088 | `semio-renderer-wgpu-pending-raster` | 110143 / 1436 |
| `semio-renderer-wgpu-shell-pointer` | **266776** / **4179** | 211906 / 3347 | `semio-renderer-wgpu-shell-activation` | 64862 / 1050 |
| `semio-renderer-wgpu-shell-actions` | **262672** / 3700 | 226899 / 3342 | `semio-renderer-wgpu-shell-transitions` | 46907 / 595 |
| `semio-os-flow-host-core` | 255061 / **4089** | 212253 / 3488 | `semio-os-flow-host-vocabulary` | 45810 / 651 |

Host builds and builds with all features are also under the limits for all ten crates.

**Left alone, because they are under the limit in this build:** `semio-plugin-runtime-ops` (232538 bytes; 282979 only with its testing features), `semio-plugin-publication-mounted` (186667), `semio-plugin-window-config` (253027), `semio-plugin-reactor-turn` (259809), `semio-framework-replication-history` (260392). `semio-plugin-decl-surface` (259238) was already being split elsewhere.

**Next to go over:** `semio-framework-replication-history`, `semio-plugin-reactor-turn` and `semio-plugin-decl-surface` (all 99% of the bytes), `semio-os-channel` (3932 lines), `semio-ui-retained-tree-tree` (3870 lines).

## The splits

Each new crate sits below the old one. The old crate re-exports the names its callers use, so no caller changes.

- **icon-drawing:** the request model, request validation and the SVG drawing. Scene preparation, raster, GPU and preview stay. Shared test helpers sit behind its `testkit` feature.
- **pending-raster:** the raster upload registry, its statics and `SceneCell`. scene-state's tests need the new crate's `testkit` feature, otherwise test threads would share these statics; this is declared.
- **shell-activation:** what a press, key chord or settle step sets off (context menu, menu bar, palette, panel tabs, drops). Six thin methods stay on `PointerCtx` for outside callers.
- **shell-transitions:** switching the app or document, extension changes, document binding and its history. `ActionsCtx` keeps a thin method for each moved one.
- **flow-host-vocabulary:** errors, port rules, widget size, authoring plans and the pure projections of a flow document. It gets the same optimisation level (2) as host-core.

Details, visibility changes and the scripts that regenerate each split are in `work/<crate>/notes.md` and `work/<crate>/split.py`.

**Registrations:** root `Cargo.toml` (`members`), `🧰️framework/Cargo.toml` (`exclude`, where the sibling crates are listed), `📋️build-owners.json`, the browser compiler's package fixture and its schema counts, and the build profile constraints with their fixture. The `Cargo.lock` files are **not** updated; command 1 does that.

## Compile it

Run these from the repository root, in this order. All of them use Cargo.

```bash
STAGE=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SPLIT-OVERSIZED-GIS-BROWSER-CRATES/stage"
export SEMIO_LANGUAGE=en
# 1. update the lock files inside the stage
repo stage lock "$STAGE"
# 2. browser target
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown --lib -p semio-renderer-wgpu-icon-drawing -p semio-renderer-wgpu-icon-export -p semio-renderer-wgpu-pending-raster -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-shell-transitions -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-activation -p semio-renderer-wgpu-shell-pointer -p semio-os-flow-host-vocabulary -p semio-os-flow-host-core
# 3. native target
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- check --lib -p semio-renderer-wgpu-icon-drawing -p semio-renderer-wgpu-icon-export -p semio-renderer-wgpu-pending-raster -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-shell-transitions -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-activation -p semio-renderer-wgpu-shell-pointer -p semio-os-flow-host-vocabulary -p semio-os-flow-host-core
# 4. the crates that call them
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown --lib -p semio-renderer-wgpu -p semio-os-flow
# 5. every landing gate, applies nothing
repo land check "$STAGE"
# 6. land it
repo land "$STAGE"
```

To compile one split at a time, keep only its two `-p` names.

## If a live file changed in the meantime

`shell-pointer` was edited live twice while this was being prepared, so expect it to change again. That split was redone on the newest version each time. At the last check all 44 base files matched the live tree. Before landing, check again:

```bash
python3 "$STAGE/../stale.py" . "$STAGE" 800
```

If it lists a file, rerun `work/<crate>/split.py` for that crate, then `python3 "$STAGE/../assemble.py" .`, which rebuilds the stage. That also drops the updated lock files, so repeat command 1. Do not use `repo land --rebase` for files whose code moved: a live edit to moved code belongs in the new crate.

The ticket is still open on purpose: its folder is 14 MB, and closing a ticket deletes folders over 10 MB, which would remove the stage. Close it after landing.

## What was checked

- **Sizes:** `measure.ts --stage=stage/tree --gis`, 1048 crates, none over. One crate could not be measured: `semio-framework-surface-paint` names a module `transform_tool` that does not exist. The live tree has the same error, so someone is probably in the middle of that edit; the browser build needs it resolved.
- **Static check** (`static-check.py`): dependency paths, names and features, module paths, no file mounted twice, no dependency cycle, no undeclared crate. One error, which is older than the split (first item below).
- **Tests without Cargo, run on the stage:** browser compiler fixtures 9 of 9 passed, build profile 24 of 24 passed, surface document 16 of 17 passed. The failing one (`WGPU restores the role successor…`, `TypeError: The URL must be of scheme file`) fails in the same way on the unchanged live tree. A script that applies its source-order checks to the staged file passes. These ran before the last refresh of shell-pointer, except surface document, which ran after it.
- **Fleet:** 20 machines answered and none is splitting these crates; g1-m09 and g1-m19 could not be reached.

Not checked: compilation, borrow errors, missing trait imports, unused-import warnings, Rust tests.

## Problems that were there before (not fixed)

1. `🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs` line 865 mounts `🧪️tests/🦀️.rs`, which does not exist here or on the three machines asked. Test builds of scene-state should fail today; after the split, pending-raster's will instead.
2. `🚰️frame-pumps/🧭️pumps/🦀️.rs` line 432 calls `finish_document_open(prepared)` with one argument, but it takes two. This should break the native build of that crate, not the browser build.
3. The test `every_palette_command_shape_has_a_live_route` looks for the routes inside `activate_search_item`; a live edit today moved them to `activate_palette_action`, so it will probably fail.
4. The surface document test above, on its own.
