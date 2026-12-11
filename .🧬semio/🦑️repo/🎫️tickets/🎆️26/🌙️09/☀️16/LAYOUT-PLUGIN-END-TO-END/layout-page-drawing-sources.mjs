/** 🪪️ Source owners required for mounted Page Drawing acceptance. */
const layout = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const drawing = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing";
const host = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost";

export const PAGE_DRAWING_COMPONENT_SOURCES = [
  "🦀️.rs", "🧱️create-layout-app/🦀️.rs", "🔀️args-bridge/🦀️.rs", "🖼️canvas/🦀️.rs",
  "🕹️layout-play-app/🦀️.rs", "🕹️layout-play-app/🖍️page-drawing-preview.rs",
  "🎭️modes/✏️edit/🛠️tools/🦀️.rs", "🎮️commands/🦀️.rs",
  "🎮️commands/👇️canvas-pointer-down/🦀️.rs", "🎮️commands/↔️canvas-pointer-move/🦀️.rs",
  "🎮️commands/👆️canvas-pointer-up/🦀️.rs", "🎮️commands/📥️canvas-drop/🦀️.rs",
  "🧵️retained-command-factories/🦀️.rs", "🧵️retained-command-factories/🖼️page-drawing/🦀️.rs",
  "🧵️retained-command-factories/🖍️drawing-gesture-dispatch/🦀️.rs",
  "⚙️engine/🎬️scene/🧵️drawing/📐️geometry/🦀️.rs", "⚙️engine/🎬️scene/🧵️drawing/📖️source/🦀️.rs",
  "⚙️engine/🖼️render-work/🦀️.rs", "⚙️engine/🖼️render-work/🖼️drawing/🦀️.rs",
].map(path => `${layout}/${path}`).concat([
  `${drawing}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs`,
  `${drawing}/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs`,
  `${drawing}/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs`,
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/🎯️editor/📖️read/🧭️lookup/🦀️.rs",
]);

export const PAGE_DRAWING_RENDERER_SOURCES = [
  "🟦️.tsx", "👆️pointer-lane/🟦️.ts", "🗂️layers-session/🟦️.ts",
  "🔶️scene/🟦️.tsx", "🔸️publish-catalogue-drag/🟦️.tsx",
].map(path => `${host}/${path}`);
