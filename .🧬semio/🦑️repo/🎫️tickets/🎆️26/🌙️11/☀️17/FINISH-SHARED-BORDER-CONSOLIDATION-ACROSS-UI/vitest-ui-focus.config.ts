import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🖼️Panel/🧪️tests/🧩️component/open.test.tsx", "🧬️contract/🧪️tests/♿️control-names/🟦️.ts", "🎬️scene/🌐️world3d/✏️drawing-plane/🧪️tests/🟦️.test.ts"],
    testTimeout: 45000,
  },
});