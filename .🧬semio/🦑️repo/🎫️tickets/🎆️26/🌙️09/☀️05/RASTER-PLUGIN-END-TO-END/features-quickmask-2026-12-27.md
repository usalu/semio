# 🎭️ Quick mask, 2026-12-27: not delivered

**No patch.** `features-quickmask-2026-12-27.patch` was deliberately not written: no half-wired mode. Live source and the stack (`port-rust-core`, `features-a`, `features-c`, `features-d`, `features-b`, `port-ui`) hold only the framework core `🔲️pixels/🎭️quick-mask` (stroke, plane, spans, overlay, Rust and TypeScript), which nothing calls.

## A wired quick mask already exists outside live

Do not build a second one. An earlier line of work wired the mode on the split-crate raster editor, which live does not have.

- Tree: `~/raster-colour-scratch-2026-12-25/viewF` (base of an earlier step: `baseD`). This is a home-folder scratch tree: keep it until the port is done.
- Patches in this ticket, incremental on that tree, not on live: `raster-colour-quick-mask-limits.patch`, `-steps.patch`, `-announce-merge.patch`. `patch -F0 --dry-run` on live fails: 10, 9 and 4 of the files they modify do not exist there. They do not contain the first version of the mode.
- Design: `design-third-round-2026-12-23.md`.
- Not read in detail and not built or run here: its completeness (Escape, reload, tool switching, fill and gradient routes) is unverified.

Mode files in `viewF`, with `E` = the raster editor folder:

| Part | Folder |
|---|---|
| mode state, enter and exit | `E/🎭️quick-mask` |
| strokes into session coverage | `E/🪄️stroke-works/🎭️quick-mask` |
| fill, gradient into coverage | `E/🪄️pixel-works/🎭️quick-mask` |
| inspection panel | `E/📌️panels/🔍️inspection/🎭️quick-mask` |
| React overlay | `🖌️Paint2dHost/✍️editing/🎭️quick-mask` |
| kernel steps | `🔲️pixels/🎭️quick-mask/🪜️job` |

## What a port onto live has to carry

- Crates and folders absent from live: `🪄️stroke-works`, `🪄️pixel-works`, `🎮️commands/🖼️pixel-commands`.
- A framework change in the plugin runtime (`limits` patch): config history scope and steps (`config_history_open`, `config_history_scope`, `config_history_step`, `config_refuses`), so undo and redo walk mask steps inside the mode and leaving it is one step. It touches the artifact-app and editor traits, editor app, config followers, typed command dispatch, history dispatch, reserved routes and media transfer.
- Edits to the surface host, gesture, wgpu `paint2d`, React editing overlay, terminology, fault notices.

Order: the plugin runtime change with its law tests; then either the split crates or a rewrite of the three mode folders against live's retained jobs; then both hosts. It needs a compiler from the first step.

## Interaction with the eyedropper patch

`features-eyedropper-2026-12-27.patch` edits `🖌️Paint2dHost/✍️editing/🟦️.tsx`, the raster host and `🎯️selection`. A port has to merge with those. The eyedropper's mask sampling reads the layer mask, not a quick mask plane.
