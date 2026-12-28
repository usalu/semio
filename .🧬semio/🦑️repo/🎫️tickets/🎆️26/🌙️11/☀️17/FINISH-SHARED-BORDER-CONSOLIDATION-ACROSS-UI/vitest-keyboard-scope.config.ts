import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧱️elements/🐚️ShellScope/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/📐️Layout/🧪️tests/🧩️component/mobile-overflow.test.ts", "🧱️elements/🎨️ColourPicker/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🎨️ColourPicker/🎨️swatches/🧪️tests/palette.test.tsx", "🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx"],
    testTimeout: 45000,
  },
});
