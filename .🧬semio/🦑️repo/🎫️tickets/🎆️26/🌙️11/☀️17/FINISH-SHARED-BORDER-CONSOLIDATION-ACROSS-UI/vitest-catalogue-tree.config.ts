import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧱️elements/🌳️Tree/🧪️tests/🧲️drag-drop.tsx", "🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🎨️Canvas/🪟️template-drag/template-transfer.test.tsx", "🧱️elements/👻️PanelGhost/ghost-render-scope.test.tsx", "🧱️elements/🧭️PanelTabBar/drag.test.tsx", "🧪️tests/🧪️owned-locale-detector-retirement/🟦️.tsx"],
    testTimeout: 45000,
  },
});