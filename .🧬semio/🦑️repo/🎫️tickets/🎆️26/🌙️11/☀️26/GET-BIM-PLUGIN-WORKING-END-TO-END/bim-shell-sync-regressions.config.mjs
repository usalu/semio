import { defineConfig } from "vitest/config";
import { transformShellSyncV1 } from "./bim-shell-sync-transform.mjs";
export default defineConfig({
  plugins: [{ name: "reviewed-shell-sync", enforce: "pre", transform: (code, id) => transformShellSyncV1(code, id) }],
  test: { include: [
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏘️window-ids-and-layout-seed/🟦️.ts",
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️panel-exclusivity/🧪️tests/🧩️component/🟦️.tsx"
  ], environment: "jsdom", maxWorkers: 1 }
});
