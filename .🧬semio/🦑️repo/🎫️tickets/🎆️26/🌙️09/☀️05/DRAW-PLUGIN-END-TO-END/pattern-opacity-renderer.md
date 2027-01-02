# Pattern opacity in Canvas2d renderers

The shared browser paint representation and native scene wire accept optional `opacity` on a pattern. Both multiply it once with the already-resolved layer opacity; missing opacity is 1. Browser fill and stroke are tested independently, and native pattern quads use the same language-neutral fixture. Asset lookup, repeat geometry, and invalidation are unchanged.

Browser Canvas2d test suite: 21 passed, receipt `20270101T064352191Z-41583-iowbbd`. The native fixture test was added but not run because this task excludes native builds.

Production release inputs: `📐️Canvas2dHost/🎨️paint/🟦️.ts`, `🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs`, and `🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🧱️pattern-paint/🦀️.rs`, all under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`.
