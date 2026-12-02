import assert from "node:assert/strict";
import { isAbsolute, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const state = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
const source = process.env.BIM_VITE_CONFIG_ROOT ?? process.cwd();
assert.ok(state && isAbsolute(state) && relative(source, state).startsWith(".."));
const configPath = resolve(source, "✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🏗️builder/🌐️vite/🟦️.ts");
const { default: configure } = await import(pathToFileURL(configPath).href);
if (process.env.BIM_VITE_EXPECT_DISTRIBUTION_REFUSAL === "1") {
  await assert.rejects(() => configure({ command: "serve", mode: "prototype" }), /Distribution source must be one literal relative coordinate/u);
  console.log("The retained BIM Vite config reproduced the distribution coordinate refusal");
  process.exit(0);
}
const serving = await configure({ command: "serve", mode: "prototype" });
assert.equal(serving.server.strictPort, true);
assert.equal(serving.worker.rollupOptions?.output, undefined);
assert.equal(serving.build.rollupOptions?.output, undefined);
assert.ok(serving.plugins.some((plugin: { name?: string }) => plugin.name === "semio-bim-stdio-format-claims"));
console.log("BIM Vite serve config accepted an external machine-state directory");
