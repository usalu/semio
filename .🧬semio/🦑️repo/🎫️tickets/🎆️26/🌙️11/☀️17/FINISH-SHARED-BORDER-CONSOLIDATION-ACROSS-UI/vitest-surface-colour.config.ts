import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧱️elements/🎨️ColourPicker/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🎨️ColourPicker/🎨️swatches/🧪️tests/palette.test.tsx"],
    testTimeout: 45000,
  },
});
