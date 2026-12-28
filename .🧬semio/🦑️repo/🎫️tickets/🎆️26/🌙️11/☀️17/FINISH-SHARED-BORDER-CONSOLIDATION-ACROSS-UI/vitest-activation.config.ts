import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/activation.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/ownership.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔒️shell-option-locks/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏭️registry-utilities/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/🟦️.tsx"],
    testTimeout: 30000,
  },
});
