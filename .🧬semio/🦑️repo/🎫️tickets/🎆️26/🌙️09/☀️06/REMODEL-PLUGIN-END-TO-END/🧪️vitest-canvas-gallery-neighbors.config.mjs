import { resolve } from "node:path";
const canvasHost = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost";
const cases = [
  "🧪️tests/🗂️gallery/🟦️.test.tsx",
  "🔤️type-ahead/🟦️.test.tsx",
  "🧪️tests/🗂️layer-contract/🟦️.test.ts",
];
export default {
  cacheDir: resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/vitest-canvas-gallery-neighbors"),
  test: { environment: "jsdom", include: cases.map(file => resolve(canvasHost, file)), maxWorkers: 1, fileParallelism: false },
};
