# 🧩️ Raster features C, 2026-12-27

**State: one patch, uncompiled, live source not edited.** No cargo, bun or browser run. The patch stack `port-rust`, `features-a`, `features-c` applies with `-F0` to copies of the live files; the resulting `.rs` files parse with `rustfmt` and the JSON parses.

- Patch: `features-c-2026-12-27.patch`. Shadow: `~/raster-features-c/{base,new}`.
- Overlap with `port-rust`: `🧵️retained-commands/🦀️.rs` and `🖼️pixel-edit/🦀️.rs` (their `port-rust-core` versions equal the base used here). Overlap with `port-ui`: none.
- `features-a` must not land without this patch: its wand toggle was a bare top-level toggle, which the tool-option law rejects. This patch moves it into the wand's option group.

## Landing

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END" && for p in port-rust-core features-a features-c; do patch -p1 --no-backup-if-mismatch < "$T/$([ $p = port-rust-core ] && echo $p || echo $p-2026-12-27).patch" || break; done
```

## 1. Tests for the wand toggle and opaque selection: done, at work level

- `select-pixels` companion tests drive `SelectPixelsWork` over an image layer: opaque, contiguous wand, global wand, from `🎯️select-pixels/🧪️tests/wand-and-opaque.json`, with the `image` crate as oracle.
- `set-paint-tool` test for `magicContiguous`; tool-option fixtures assert the toggle.
- Not a mounted app test (no `selectPixels` action dispatched through a mounted editor).

## 3. Magic eraser: done

- `erase-similar` is now a `RasterMutation` with its inverse (restores the previous image asset, as a painted stroke does). Wired through targets, KINDS, graphql, proto, JSON, TS, binary (tag 30) and text codecs, grammar.
- The kernel `pixels/✍️editing/🧽️similar` existed but was not mounted; it is now.
- `magicErase` command on the retained pixel-edit route (progress, cancel), and in the chunked pixel computation: flood phases when contiguous, one granted pass when global.
- Tool `paintMagicEraser` (shift+e) with tolerance, Contiguous and target options; surface pointer and keyboard, and the wgpu writer. `Paint2dHost` already dispatched `magicErase`.
- It reuses the unmounted leaf and command files that were already in live, without their transparency lock (the live model has none).
- Tests: `🧽️erase-similar/🧪️tests` (table plus inverse), the existing similar-pixel kernel tests (Rust and TS twin), tool fixtures, wire-law counts (commands 98, proofs 98).
- Added after review: `erase-similar` in the mutation manifest and catalog kinds; a Python reference branch and feature rows in `mutate-raster-1` (and the Rust subject's pixel list); a `magicErase` case in the pixel-edit fixture. The pixel-edit companion harness also built four commands without their `press` field, which would not compile; fixed in the same file.
- **Still open:** no committed `spec-vector` quintets for `erase-similar` (they are printed by the Rust emitter after the first build, not written by hand). Catalog tag 30 is also claimed by the unmounted `change-layer-style` leaf.

## 4. Guides, rulers, snapping: already present, nothing changed

The audit is wrong. The surface has `📏️rulers`, `🧭️view-aids` and `🧲️snapping`; `RasterHost` builds a snapper that the transform tool and guide drag use; React draws `ViewAidsOverlay` and uses `useViewSnap`; the wgpu host handles guide pointers. Confirmed by reading only. Whether painting and marquee selection should snap is a product choice that I did not change.

## 2. Sample all layers: not done

The wand samples inside the retained selection job, which reads one layer's image. Sampling all layers needs the document composite job run inside it (its own allocation quotes, cancel and close), then resampled into the layer's grid. The eyedropper reads in each host, so it needs a setting both hosts honour. Doing this blind, without a compiler, was not credible.

## 5. Quick mask: not done

It is a new mode: an editable coverage plane that every paint command targets instead of the layer, with an overlay in both hosts. It should build on the selection refinement and paint kernels as its own change.

## 6. SVG import through the host: not done

It could not be made complete here. It needs a rasterizer interface with a React and a wgpu/native implementation in the framework's file-import path (`ShellHost` area, which `port-ui` is changing), then the accept list and import kind. Enabling only one host would offer files that fail in the other.

## Run after landing

Through `repo`: pixels similar tests; raster mutation (pixels companion), codec, editor command, mode and wire-law tests; surface paint tests. Then in a browser: magic eraser click contiguous and global, on pixels and mask, undo, on a large layer with cancel.
