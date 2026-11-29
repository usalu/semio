import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const ui = resolve("🧰️framework/🔨️modules/🖱️ui");
const entry = resolve(ui, "🎯️targets/⚛️react/📦️packages/🟦️typescript");
export default defineConfig({
  resolve: { alias: [{ find: /^@semio-tech\/ui-react$/, replacement: resolve(entry, "🟦️.tsx") }] },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(ui, "🧪️tests/🧹️react-environment/🟦️.ts")],
    include: [
      resolve(ui, "🧱️elements/🎨️Canvas/🧪️tests/dock-content.test.tsx"),
      resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎫️shell-holds/🟦️.ts"),
      resolve(ui, "🧪️tests/🛟️chrome-panel-safe-area/🟦️.ts"),
    ],
  },
});
