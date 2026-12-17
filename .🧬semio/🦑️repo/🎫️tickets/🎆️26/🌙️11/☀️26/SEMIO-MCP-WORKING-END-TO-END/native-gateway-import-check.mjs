import { resolve } from "node:path";

const entrypoints = (process.argv.length > 2
  ? process.argv.slice(2)
  : ["🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/📜️script.ts"]).map(path => resolve(path));
const outcome = await Bun.build({
  entrypoints,
  target: "bun",
  packages: "external",
  write: false,
}).catch(error => ({ success: false, logs: error.errors ?? [error] }));

for (const log of outcome.logs) {
  console.log(JSON.stringify({ message: log.message, file: log.position?.file, line: log.position?.line }));
}
if (outcome.success) console.log(JSON.stringify({ result: "resolved", entrypoints }));
else process.exitCode = 1;
