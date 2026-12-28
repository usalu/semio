import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules/🖱️ui"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/🪟️Window/🧪️tests/**/*.tsx", "🧱️elements/🖼️Panel/🧪️tests/🧩️component/open.test.tsx", "🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/🟦️.tsx", "🧱️elements/⌨️Command/🧪️tests/🧩️component/🟦️.tsx"],
    testTimeout: 45000,
  },
});
