import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  test: {
    globals: true,
    env: { DRAW_BENCH: "1" },
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🧪️tests/*/*.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-*/*.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/*.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🧪️tests/*.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/*/🟦️.{tsx,ts}"],
    testTimeout: 30000,
  },
});
