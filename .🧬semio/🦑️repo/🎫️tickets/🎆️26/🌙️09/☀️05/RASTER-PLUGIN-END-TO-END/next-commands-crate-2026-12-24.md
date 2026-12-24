# 📦️ Where symmetry, pattern fill and rotate go

No new crate. They go into the existing `semio-s-artifact-raster-raster-editor-commands-3`, which has room.

`R` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`, `E` = `R/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `C` = `E/🎮️commands`.

## Room (measured on `/private/tmp/r5`, 2026-12-24)

| Crate | Bytes of 262144 | Files of 32 | Lines of 4000 |
| --- | ---: | ---: | ---: |
| `editor-commands-3` | 8530 | 3 | 168 |
| `editor-commands` lib-test | 260977 (landing state: 735 left) | 18 | 2409 |
| `editor` lib-test | 246566 | 22 | 3054 |

## Crate (exists)

| Item | Value |
| --- | --- |
| Name | `semio-s-artifact-raster-raster-editor-commands-3` |
| Mount file | `C/🪜️commands-3/🦀️.rs` |
| Manifest | `C/🪜️commands-3/📦️packages/🦀️rust/Cargo.toml` |
| Already registered | `R/Cargo.toml` (`members`, `[workspace.dependencies]`), `📋️build-owners.json`, `R/📦️packages/🦀️rust/📜️script.ts`, dependency of `editor-commands` |

None of these registrations changes. A new dependency of the manifest changes `R/Cargo.lock`. Widen the manifest `description` and the `//!` line of the mount file.

## Per command

Folder names and ids are proposals. "Rotate" is read as rotating the canvas: `transformImage` already rotates a layer's pixels.

| Command | Folder under `C` | Id / keyword | Likely new dependencies |
| --- | --- | --- | --- |
| symmetry setting | `🪞️set-symmetry` | `setSymmetry` / `symmetry` | none (config lives in `editor-session`) |
| pattern fill | `🏁️fill-pattern` | `fillPattern` / `fill-pattern` | `semio-framework-pixels` |
| rotate | `🔃️rotate-canvas` | `rotateCanvas` / `rotate-canvas` | `mutations-layers`, `mutations-layer-props` |

| Step | File |
| --- | --- |
| `#[path = "../<folder>/🦀️.rs"] pub mod …;` in `commands` | `C/🪜️commands-3/🦀️.rs` |
| extend the `commands_3` re-export, extend the matching `use crate::commands::{…}`, append the row at the END of `app_commands!` | `C/🦀️.rs` |
| retained id and publication contract (or the job list the route belongs to) | `C/🔭️view/📇️contracts/🦀️.rs` |
| proof list | `E/🖥️app/🦀️.rs` |
| command definition, description, job classification, keybinding (EN, DE) | `E/🔌️app-assembly/🦀️.rs` |
| args decoding | `E/🔁️action-bridge/🦀️.rs` |
| `every_command()`, keyword match, counts, `artifact_lane` | `E/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs` |
| shortcut and authority fixtures | `E/🔌️app-assembly/🧪️tests/shortcuts.json`, `✏️s/🔌️plugins/🖨️raster/🧪️tests/🧫️fixtures/🔏️publication-authority/🔣️.json` |
| describe run | `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` |

## The 735 bytes

`C/🦀️.rs` is inside `editor-commands`, so the rows cost that budget: three rows plus the two list extensions are about 320 bytes (estimate). That fits.

Nothing else fits reliably. Keep handlers, work and tests in `commands-3`. Do not add the symmetry expansion to `🖌️paint-stroke` or a pattern branch to `🖼️pixel-edit` (both `editor-commands`): put stroke symmetry in the `mutations-pixels` leaf and the pattern kernel in `semio-framework-pixels`. If `paint_stroke_leaf` has to pass a symmetry field through, count its bytes first. If it does not fit, move a whole command out of `editor-commands` into `commands-3` before adding.

`editor-commands-2` is at 32 of 32 files: add nothing there.
