import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  test: {
    globals: true,
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🎊️instance-celebration/🧪️tests/🟦️.test.tsx","🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🌎️world3d-camera-and-paint/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/🟦️.tsx"],
    testTimeout: 30000,
  },
});
