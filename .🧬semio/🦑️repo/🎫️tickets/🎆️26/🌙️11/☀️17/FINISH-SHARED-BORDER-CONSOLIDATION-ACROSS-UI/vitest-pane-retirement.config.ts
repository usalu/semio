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
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗃️shell-store-reducer/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/♿️action-argument-gate/🟦️.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🪝️port.test.ts",
  "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🌱️artifact-creation-contracts/🟦️.ts"
],
    testTimeout: 30000,
  },
});
