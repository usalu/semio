import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    maxWorkers: 2,
    include: ["🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx", "🧪️tests/🧪️owned-locale-detector-retirement/🟦️.tsx", "🧱️elements/🧭️PanelTabBar/compact.test.ts", "🧱️elements/🪢️SharedBorderRow/shared-border.test.tsx"],
    testTimeout: 45000,
  },
});