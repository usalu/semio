# Second wave mount: colour, geometry, content

Nothing was compiled (no `cargo build/check/test`, no `tsc`, no browser or native run). Every Rust edit is unverified.

## Apply
`patch -p1 -E < second-wave-mount.patch` from the source root. `-E` is needed: without it macOS `patch` leaves the three deleted files behind empty.

| Order | File (in `second-wave-mount/`) | Step | Files |
| --- | --- | --- | --- |
| 1 | `part-1-colour.patch` | r5-newbase → r5-colour | 193 (4 added) |
| 2 | `part-2-geometry.patch` | r5-colour → r5-geometry | 81 (6 added, 2 deleted) |
| 3 | `part-3-content.patch` | r5-geometry → r5 | 181 (2 added, 1 deleted) |

`second-wave-mount.patch` is the three concatenated. No binary files. A `--dry-run` of the concatenation reports false failures, because later parts build on earlier ones.

| Check | Result |
| --- | --- |
| Combined patch on a clone of r5-newbase (`-F0`) | exit 0, no rejects or fuzz, all 326 named paths equal r5 |
| Combined patch on a scratch copy of the touched live files | **one rejected hunk**: `🧰️framework/Cargo.lock` |
| `--dry-run` of part 1 on the live checkout | exit 0 (parts 2 and 3 cannot be dry-run alone) |

The rejected hunk adds `semio-framework-surface-paint-auto-pick` and `-zoom` to one dependency list of the framework lock; regenerate the lock or add the two lines by hand. The live checkout has moved since the rebase in 9 of the touched files (both lock files, `Cargo.toml` of the framework, `📋️build-owners.json`, two wgpu shell files, three `Paint2dHost` files). Their hunks apply, but the combination is untested, notably the `Paint2dHost` TSX.

## Numbers and shortcuts
| Item | Value |
| --- | --- |
| `change-layer-alpha-locked` | binary tag 30, mutation proto field 31 |
| `erase-similar` | tag 31, field 32 |
| `change-layer-style` | tag 32, field 33 |
| Next free | tag 33, field 34 |
| Diff proto `RasterLayerPatch` | `alpha_locked` 17, `layer_style` **18** (was also 17) |
| Snapshot proto `style` | pixel 15, group 11 |
| Tool keys added | `shift+e` magic eraser, `z` zoom |
| Command keys added | `n` / `shift+n` brush preset, `shift+a` select opaque, `shift+s` drop shadow, `shift+o` outline |

No key is used twice across the shortcut table and the 23 tools; `mod+shift+a` is not used.

## Conflicts resolved (same in every snapshot that has them)
| File | Resolution |
| --- | --- |
| `set-paint-tool` | one `switch` helper takes booleans and `on`/`off`, for `gradientDither` **and** `magicContiguous`: the magic eraser select sends `on`/`off`, which `as_bool` refused. Rust test covers both. |
| surface `✍️gesture` | pen pressures and the retouch point fit both kept; fitted retouch strokes truncate `pressures` to the point count |
| wire and action bridge laws | live publication lanes plus `RASTER_STROKE_TOOL_IDS` |
| plugin stores `🦀️.rs`, typed-operation unit | live `config_followers` only |
| raster `📜️script.ts` | live package list plus `editor-commands-3`, `merge-set`, `opaque-coverage` |

## Geometry's history ledger: not mounted
The trait hook `config_follows_history`, the store field, the revalidation loop, the publication record, the module mount and the raster app override are gone. `🧰️framework/.../🔌️plugin` is identical to r5-newbase in all three snapshots.

`🔌️plugin/🧵️instance/🏪️stores/🧲️history-companions/` itself is already in r5-newbase and the live checkout, mounted nowhere. The patch does not touch it. It can be deleted.

## Undo takes back the selection
`config_follows_document_edit` declares `transformImage`, `transformSelection`, `nudgeLayer`, `deleteSelection`. No wave command publishes a document edit together with a pixel selection (magic eraser, stroke selection, merge and flatten publish the document only; select opaque publishes the selection only), so none was added.

## Faults found by the verification and fixed (in part 3)
| Fault | Fix |
| --- | --- |
| proto field 17 used twice in `RasterLayerPatch` | `layer_style = 18` |
| `raster-command-tests` mounts `select-pixels` without `opaque-coverage` | dev-dependency and lock edge |
| `raster-io-media-bridge` mounts `composite-and-media` without `pixels-colour` and `pixels-layer-style-render` | dependencies and lock edges |

## Checks
| Check | Result |
| --- | --- |
| `verify/check-crates.ts` (mounts, includes, `semio_*` dependencies, `crate::` roots; 5538 crates) | nothing new against r5-newbase in any snapshot |
| `content/check-deps.ts` | 1660 workspace members resolve |
| `verify/check-new-crates.ts` | the 6 added crates are workspace members, locked and in `📋️build-owners.json` |
| Source limits, raster | all within; `editor-commands` lib tests 1167 bytes left, `editor-commands-2` 32 of 32 files |
| Source limits, framework | over, as before the wave: `surface-paint` lib tests (281030 bytes, 5365 lines), `retained-tree-tree` (4026 lines), `draw-contract` (4434 lines) |
| Raster TS tests in r5 (83 files) | 555 pass, 4 skip, 3 fail, 1 error |

The 3 failures and the error also occur in r5-newbase: two fault-notice laws (`raster.tiles.*`, `raster-image-tiles-require-retained-work` unclassified; `raster.composite-work-transferred` stale), and the image-tiles test, which cannot resolve `../📡️replication/🆔️ids/🟦️.ts` through the temporary `node_modules` link into the live checkout.

## Unverified
- All Rust: types, match exhaustiveness (checked only by sibling-name search), borrow rules, tests.
- English and German labels of new commands, tools and shortcuts were checked only through the TS tables and the `LocalizedLabel` signature.
- Three UI law crates cannot be measured in the copy (test inputs absent).
- Framework TS tests were not rerun in this step.
- `mutate-raster-1` has no cases for `change-layer-alpha-locked` and `erase-similar`.
- Open items of the three `decisions.md` files still apply.

## Still to run
1. Lock update for all workspaces that build the changed framework crates.
2. Describe run for `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` (new commands and arguments).
3. Rust check and tests: raster workspace, pixels, surface paint, UI, wgpu, plugin stores (`config_follows`), release `render_cost` in raster-io.
4. TS typecheck and the framework TS tests; wasm build; a browser pass (curves, pen, stroke selection, zoom and auto-pick, thumbnails, drop, export scale, layer styles, undo of a moved selection).

## Refresh 12-24 00:11
Parts and concatenation now hold 194 (part 1), 81 (part 2) and 199 (part 3) files and equal the current `/private/tmp/r5` on every touched file; the counts in the tables above are from the first build. The first build's concatenation is `second-wave-mount-before-6c.patch`. All post-build r5 fixes are in part 3, except the brush preset borrow (part 1). Fixes in files that later parts also change (export, action bridge) could not be moved into part 1.
