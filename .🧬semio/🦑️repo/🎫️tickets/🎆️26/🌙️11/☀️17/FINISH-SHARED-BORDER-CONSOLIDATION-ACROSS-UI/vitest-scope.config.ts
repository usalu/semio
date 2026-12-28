import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  server: { fs: { strict: false } },
  test: {
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: [
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📂️picked-file-opening/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛬️picked-files/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🔁️notice-retry/🟦️.tsx",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-steps.test.ts"
],
    testTimeout: 30000,
  },
});
