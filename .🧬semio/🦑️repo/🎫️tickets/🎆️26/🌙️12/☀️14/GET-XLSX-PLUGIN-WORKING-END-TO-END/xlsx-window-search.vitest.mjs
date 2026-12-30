import { defineConfig } from "vitest/config";
export default defineConfig({ test: { environment: "jsdom", include: [
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/⌨️tool-line/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧩️component/window-search-commands.test.ts"
], maxWorkers: 1, fileParallelism: false } });
