# Flow authored layout verification map

No single existing low-cost suite was found that reads the real built-in Flow manifest and compares both native and browser width solving. The actual `flow-play` assembly is `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️app-assembly/🦀️.rs`. Its Edit and Generate Rust unit tests call their real `layout()` functions but only check that expected window IDs occur in serialized output; they do not assert axis, order, fractions or browser/native parity. The editor package is `semio-s-artifact-flow-flow-editor`; its dependency closure is substantial, so no additional Cargo test was submitted during another native admission.

The shared fixture `🐚️Shell/🧪️tests/🧫️fixtures/🎯️focus-window-of-kind/🔣️.json:198–205` contains the Flow Edit row (`flow-main`, `flow-preview`, `flow-compiled-dag`, `0.5/0.3/0.2`) and the reopening result (`0.7/0.3`). Browser test `🧪️tests/🎯️focus-window-of-kind/🟦️.ts` runs `openedWindowLayoutV1` against this data. Native `🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🎯️focus-window-of-kind/🦀️.rs:94` checks the same rows against `open_window_to_right`, but it is a shell integration target. These fixtures are independently authored constants and do not prove they still match the live Flow manifest. Generate is not represented in this reopening fixture.

The normal bounded browser test command is:

```sh
repo test-file -- '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️focus-window-of-kind/🟦️.ts'
```

It was submitted, remained in the host-capacity queue behind Cargo reservations, and was cancelled before launch. No pass or fail is claimed. The base native companion `semio-renderer-wgpu-dock-laws::app_mode_layout_tests::every_window_instance_of_the_active_mode_is_laid_out_at_its_authored_fraction` and `every_painted_body_is_its_solved_frame` run actual DockState geometry on shared fixture cases, but those cases currently cover other apps rather than Flow. The previous attempt to run the latter was cancelled in generated-source preparation; see `wgpu-hosted-dock-solver-test-map.md`.

## Practical acceptance seam

When a current held Flow manifest is already available through its authorized publication/receipt lane, a lightweight consumer can compare its `flow-play` app ID, Edit default mode, declared window kind IDs and labels/body keys, mode-to-layout references, ordered horizontal stacks and explicit size fractions against the shared neutral vector. The real Edit vector is Flow/Preview/DSL `0.5/0.3/0.2`; Generate is Generations/Form/Preview `0.22/0.43/0.35`. Verify the held manifest's identity and lifetime with its existing holder before copying or reading it; do not substitute a stale manifest or run an editor Wasm build just to synthesize evidence. No held Flow manifest was inspected in this pass.

Add Generate and Flow Edit rows to the same neutral layout fixture consumed by the base DockState laws and browser layout/opening test, then compare the fixture to `create_flow_app()` in the existing editor test when that crate is already built. The existing React focus law verifies the reopening algorithm rather than actual pixel widths, while DockState laws solve native frame rectangles; a browser geometry harness must additionally mount the production layout at explicit widths if pixel-width parity is required. A separate hosted-shell test must prove those trees are selected for the guest and survive focus/refresh; pure solver tests cannot prove routing or authority. No implementation was changed.
