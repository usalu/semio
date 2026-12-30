import { resolve } from "node:path";
import {defineConfig} from "vitest/config";
const runner = resolve(process.cwd(), "node_modules/vitest/dist");
export default defineConfig({
resolve: { alias: [
  { find: /^vitest$/, replacement: resolve(runner, "index.js") },
  { find: /^vitest\/suite$/, replacement: resolve(runner, "suite.js") },
] },
test:{environment:"jsdom",fileParallelism:false,include:["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx"]}});
