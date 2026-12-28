const { resolve, join } = require("node:path");
const { pathToFileURL } = require("node:url");
const toolPath = resolve("node_modules/vitest/vitest.mjs");
const output = join(__dirname, "🗑️generated");
process.env.SEMIO_VITEST_POLICY = JSON.stringify({
  version: 1, cwd: process.cwd(), toolPath, runtime: process.execPath, coverageRuntime: process.execPath,
  cacheRoot: join(output, "vitest"), coverageDirectory: join(output, "coverage"), budgetMs: 300000, maxWorkers: 2,
});
process.argv = [process.execPath, toolPath, "run", "--configLoader", "native", "--config", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts", "--reporter=dot", "--maxWorkers=2", "--testTimeout=45000", ...process.argv.slice(2)];
import(pathToFileURL(toolPath).href);
