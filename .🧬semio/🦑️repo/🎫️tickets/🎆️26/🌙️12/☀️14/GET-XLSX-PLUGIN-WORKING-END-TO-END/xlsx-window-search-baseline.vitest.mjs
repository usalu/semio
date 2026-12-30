import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { defineConfig } from "vitest/config";
const source = process.env.XLSX_SEARCH_BASELINE;
if (!source) throw Error("Provide the held baseline checkout snapshot");
const replaced = new Set([
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx",
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx",
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧭️mode-layout-state-and-sync/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx",
  "🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command/🟦️.tsx"
]);
export default defineConfig({
  plugins: [{
    name: "xlsx-window-search-baseline",
    enforce: "pre",
    load(id) {
      const file = relative(process.cwd(), id.split("?")[0]);
      if (replaced.has(file)) {
        console.log("Loading baseline " + file);
        return readFileSync(join(source, file), "utf8");
      }
    }
  }],
  test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/⌨️tool-line/🟦️.tsx"], maxWorkers: 1, fileParallelism: false }
});
