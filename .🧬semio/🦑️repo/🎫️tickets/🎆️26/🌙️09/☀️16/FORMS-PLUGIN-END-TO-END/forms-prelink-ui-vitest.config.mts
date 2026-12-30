import { resolve } from "node:path";
const ui = "🧰️framework/🔨️modules/🖱️ui";
export default {
  root: process.cwd(),
  cacheDir: resolve(import.meta.dir, "🗑️generated", "tree-tests"),
  esbuild: { jsx: "automatic" },
  test: { setupFiles: [ui + "/🧪️tests/🧹️react-environment/🟦️.ts"], environment: "jsdom", maxWorkers: 1, fileParallelism: false, include: [
    ui + "/🔨️modules/🛟️chrome-safe-area/🧪️tests/🟦️fractional-host.test.tsx",
    ui + "/🧱️elements/🖼️Panel/🧪️tests/🧩️component/🟦️.tsx",
    ui + "/🧱️elements/🌳️Tree/🧪️tests/🏷️property-label-wrap/🟦️.tsx",
    ui + "/🧱️elements/🌳️Tree/🧪️tests/drag-places.test.tsx",
  ] },
};
