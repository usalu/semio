# Draw Changes Since December 4

This is a read-only audit from 2026-12-07. Nothing was compiled or run.

## Changes

There are 50 committed files across three commits: `3093924cda3` (Dec 4), `4061a9d158a` (Dec 6) and `96fec9c850d` (Dec 7). Two `Cargo.lock` edits, for the bridge and for drawing, are staged but not committed.

| Area | Files |
| --- | --- |
| Rust sources (`.rs`): editor, io/export, schema/scene, viewer and tests in the drawing artifact tree | 39 |
| Manifests: the bridge and two hub app crates | 6 |
| TypeScript: scene/paint `🟦️.ts` | 2 |
| JSON fixtures | 3 |

About 23 of the 50 files are tests or fixtures. The following paths have not changed since Dec 4:
- `✏️s/🧑‍💻dev/🎭️variants/🖍️draw`
- `📐️drawing-contract`
- `🕸️graph/🖊️drawing`
- `🎨️draw-canvas-svg-agreement`

## Packages

- **Cargo:**
  - Bridge: `semio-draw-mutation-bridge`.
  - Artifact: about 45 `semio-s-artifact-draw-drawing-*` crates.
  - Hub: `semio-hub-draw`, `semio-hub-draw-component`, `semio-hub-draw-viewer-app`, `semio-hub-draw-editor-app` and `semio-hub-draw-guest-tests`.
  - Framework: `semio-framework-graph-drawing`.
- **TypeScript:** `@semio-tech/draw-js`, with targets `test`, `browser-acceptance`, `publication-authority-audit`, `utility-action-policy` and `browser-oracle-check`; also `@semio-tech/draw-drawing-rs`.

## Breakage Check

No static breakage was found:
- No changed file has conflict markers.
- Every `#[path]` and `mod` target resolves.
- Every relative TypeScript and MJS import resolves.
- Every Cargo `path =` dependency exists.
- The three changed fixtures parse.

Type errors and failing tests are not ruled out, because this audit compiled nothing. The current-source native check, the Wasm publication and the browser verification all still need to run.
