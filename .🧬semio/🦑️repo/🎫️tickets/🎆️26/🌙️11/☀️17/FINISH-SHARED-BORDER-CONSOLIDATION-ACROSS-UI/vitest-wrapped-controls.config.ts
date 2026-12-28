import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧪️tests/📊️table-column-model/🟦️.ts", "🧱️elements/🖱️ContextMenu/🧪️tests/**/*.tsx", "🧱️elements/🧪️NavbarExampleSelect/🧪️tests/🟦️.tsx", "🧱️elements/{💡️ChromeControlHint,🔀️Toggle,🔘️Button,🏷️Label}/🧪️tests/**/*.tsx", "🧱️elements/🏷️Label/🧪️tests/*.tsx", "🧱️elements/🎛️ToggleGroup/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🪢️SharedBorderRow/*.test.tsx"],
    testTimeout: 45000,
  },
});
