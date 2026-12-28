import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, stat } from "node:fs/promises";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const ticket = resolve(process.argv[2]!);
const core = resolve(process.argv[3]!);
const stage = join(ticket, "🗑️generated", "remote-wasm-opt");
const component = "semio_hub_block_component";
const wasmOpt = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🟦️.ts";
const offload = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts";
const { pluginCoreExtentV1, pluginWasmOptToolV1 } = await import(resolve(workspace, wasmOpt));
const { offloadCommandV1, offloadModeV1 } = await import(resolve(workspace, offload));
const expected = 177_964_756;
const input = join(stage, "input.wasm");
const output = join(stage, "optimized.wasm");
const digest = async (path: string) => {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest("hex");
};
await mkdir(stage, { recursive: true });
if ((await stat(core)).size !== expected) throw Error("Unexpected core extent");
if (!(await stat(input).catch(() => undefined))) await copyFile(core, input);
const [original, copied] = await Promise.all([digest(core), digest(input)]);
if (original !== copied || (await stat(input)).size !== expected) throw Error("Core changed during capture");
const { command, args } = pluginWasmOptToolV1({ repoRoot: workspace }, pluginCoreExtentV1(input), component);
const binary = await digest(command);
console.log(JSON.stringify({ mode: offloadModeV1(process.env), inputSha256: copied, binarySha256: binary, expected, args }));
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
const result = await offloadCommandV1({
  tool: { name: "wasm-opt", digest: binary },
  arguments: ["@root/in/core.wasm", ...args, "-o", "@root/out/core.wasm"],
  inputs: new Map([["in/core.wasm", input]]),
  outputs: new Map([["out/core.wasm", output]]),
  root: stage,
  environment: process.env,
  label: "wasm-opt semio-hub-block-component/semio_hub_block_component.core.wasm",
  key: null,
  signal: stop.signal,
  onStage: (state: string) => console.log(state)
});
console.log(JSON.stringify(result));
if (result.kind !== "done") process.exitCode = 1;
else console.log(JSON.stringify({ bytes: (await stat(output)).size, sha256: await digest(output) }));
