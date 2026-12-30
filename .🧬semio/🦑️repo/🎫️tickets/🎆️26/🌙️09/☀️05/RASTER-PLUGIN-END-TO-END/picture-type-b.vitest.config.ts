import { resolve } from "node:path";
import {defineConfig} from "vitest/config";
const runner = resolve("/Users/ueli/Documents/semio/node_modules/vitest/dist");
export default defineConfig({
resolve: { alias: [
  { find: /^vitest$/, replacement: resolve(runner, "index.js") },
  { find: /^vitest\/suite$/, replacement: resolve(runner, "suite.js") },
] },
test:{environment:"node",fileParallelism:false,include:["🧰️framework/**/📐️picture-limit/🧪️tests/🟦️.ts","🧰️framework/**/📐️picture-limit/🧪️tests/untyped-picture.test.ts"]}});
