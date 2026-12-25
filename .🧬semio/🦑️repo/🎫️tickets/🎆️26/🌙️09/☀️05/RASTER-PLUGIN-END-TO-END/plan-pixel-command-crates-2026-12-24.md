# 📦️ Plan: pixel commands into their own crates

`E` = `…/✳️any/✏️editor`. Sizes measured on `/private/tmp/r6` (limit 262144 bytes, 32 files, 4000 lines).

## Now

| Crate | lib bytes | lib-test bytes |
| --- | ---: | ---: |
| `editor-commands` | 260072 | 261547 |
| `editor` | 247565 | 261776 |
| `editor-commands-2` | 95211 (32 of 32 files) | 95211 |
| `editor-geometry` | 49458 | 76436 |

`editor-commands` and `editor` have no room. Every port must take code out of them.

## Layers (lowest first; no cycle)

| Crate | Folder | Holds | Depends on |
| --- | --- | --- | --- |
| `editor-authoring` (exists now) | `E/🪄️authoring` | touched-tile authoring and **the blob writer** (`AuthoringJob`) | host pixel pipeline, model, plugin. No command types. |
| `editor-pixel-commands` | `E/🎮️commands/🖼️pixel-commands` | payloads of `fillRegion`, `applyFilter`, `fillSelection`, `transformImage`, `paintGradient`, `magicErase`, `deleteSelection`, `retouchStroke`, `paintStroke`; handlers refuse (retained only) | session, mutations |
| `editor-commands` | unchanged | `RasterCommand`, re-exports the payloads | the above |
| `editor-pixel-works` | `E/🪄️pixel-works` | one `AuthoredLeafWork` for every command above and for `resizeImage`, `transformSelection`; `draft-preview` reads | `editor-commands`, `editor-authoring` |
| `editor-stroke-works` | `E/🪄️stroke-works` | paint-stroke stream work and its parts | `editor-commands`, `editor-authoring` |
| `editor` | | only registers the factories | all |

`AuthoredLeafWork` is one state machine: plan (layer, target, leaf, intent from the leaf, config rows) → `AuthoringJob` → set each witness → emit one transaction. It never emits a leaf without an authored witness. It replaces `🖼️pixel-edit`'s own machine and the synchronous handlers.

`image-tiles` keeps its own write loop for now; it can move onto `editor-authoring` later.

Sizes of the new crates are estimates: each well under 120000 bytes.

## Later commands

| Command | Place |
| --- | --- |
| symmetry | setting in `commands-3`; expansion in the paint-stroke leaf (`mutations-pixels`), so `stroke-works` is unchanged |
| pattern fill | payload in `pixel-commands`, kernel in `semio-framework-pixels`, one plan arm in `pixel-works` |
| rotate canvas | `commands-3` (layer mutations, no pixels) |

## Open decisions

1. **Live stroke preview.** Part B removed the preview pixel path. Proposal: the stroke work materializes the touched tiles of the draft into the session's resident tiles (same `EditAuthor`, no blob writes until release).
2. **Selections over `MAXIMUM_INLINE_SPANS` runs** need a tiled mask and nothing produces one. Proposal: blank mask plus tile-wise `EditJob` over the runs, in `editor-authoring`, stored before the leaf names it.
3. Leaf structs require a witness when built. The work holds the draft leaf and writes the authored witness before emit.
