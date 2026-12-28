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
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🧪️tests/🟦️.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏯️tool-run-trace/🧪️tests/🧩️component/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/⏯️tool-run-trace/🧪️tests/🧩️component/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/⏯️tool-run-trace/🧪️tests/🧩️component/🟦️.ts"],
    testTimeout: 30000,
  },
});
