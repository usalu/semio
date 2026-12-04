import assert from "node:assert/strict";
import { realpathSync } from "node:fs";
import { join, resolve } from "node:path";

const [variant, port] = process.argv.slice(2);
assert.match(variant, /^fem[23]d$/u);
assert.ok(Number.isInteger(Number(port)) && Number(port) > 1024 && Number(port) < 65536);
const workspace = process.cwd();
const paths = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));
const cache = join(paths.repositoryCachePartitionRootDataV1(workspace, "products"), "fem-react-current", variant, port);
const vite = realpathSync("node_modules/vite/bin/vite.js");
const stylesheet = realpathSync("node_modules/@xyflow/react/dist/style.css");
const config = resolve("✏️s/🧑‍💻dev/🎭️variants/🏗️fem/🏗️builder/🌐️vite/🟦️.ts");
console.log(JSON.stringify({ variant, port: Number(port), vite, stylesheet, cache }));
const host = Bun.spawn([process.execPath, vite, "--mode", "prototype", "--config", config, "--configLoader", "native", "--host", "127.0.0.1", "--port", port, "--strictPort", "--clearScreen", "false"], {
  cwd: workspace, stdin: "ignore", stdout: "inherit", stderr: "inherit",
  env: { ...process.env, SEMIO_PLUGIN: variant, VITE_SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", VITE_SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", SEMIO_VITE_HMR: "0", SEMIO_VITE_CACHE_DIRECTORY: cache },
});
process.exitCode = await host.exited;
