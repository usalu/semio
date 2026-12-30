import { resolve } from "node:path";
import {defineConfig} from "vitest/config";
const runner = resolve("/Users/ueli/Documents/semio/node_modules/vitest/dist");
export default defineConfig({
resolve: { alias: [
  { find: /^vitest$/, replacement: resolve(runner, "index.js") },
  { find: /^vitest\/suite$/, replacement: resolve(runner, "suite.js") },
] },
test:{environment:"jsdom",fileParallelism:false,include:["🧰️framework/**/🔄️transform/🧪️tests/⌨️held-commit/🟦️.tsx","🧰️framework/**/🔄️transform/🧪️tests/⎋️crop-cancel/🟦️.tsx","🧰️framework/**/🔄️transform/🧪️tests/🖱️pointer-owner/🟦️.tsx","🧰️framework/**/🔄️transform/🧪️tests/⏪️late-refusal/🟦️.tsx"]}});
