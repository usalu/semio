const { join, resolve } = require("node:path");
const { pathToFileURL } = require("node:url");

const [config, ...filters] = process.argv.slice(2);
const toolPath = resolve("node_modules/vitest/vitest.mjs");
const output = join(__dirname, "🗑️generated");
process.env.SEMIO_VITEST_POLICY = JSON.stringify({
  version: 1,
  cwd: process.cwd(),
  toolPath,
  runtime: process.execPath,
  coverageRuntime: process.execPath,
  cacheRoot: join(output, "renderer-vitest"),
  coverageDirectory: join(output, "coverage"),
  budgetMs: 300000,
  maxWorkers: 1,
});
const list = process.env.SEMIO_VITEST_LIST === "1";
process.argv = [
  process.execPath, toolPath, list ? "list" : "run",
  "--configLoader", process.env.SEMIO_VITEST_CONFIG_LOADER ?? "native", "--config", config,
  ...(list ? ["--filesOnly", "--json"] : ["--pool=threads", "--maxWorkers=1"]), ...filters,
];
import(pathToFileURL(toolPath).href);
