/** 🧭️ Offers the verified primary core through the enrolled checkout's standard command offload. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, readFile, stat } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

const [root, optimizer, uploadLimit] = process.argv.slice(2);
const uploadMilliseconds = uploadLimit === undefined ? undefined : Number(uploadLimit);
if (!root || !optimizer || process.argv.length > 5 || process.env.SEMIO_UNIT_CACHE_WORKSPACE_ROOT !== process.cwd()) {
  throw Error("Run from the enrolled checkout with a fresh ticket output directory, the retained optimizer path, and an optional upload timeout in milliseconds");
}
if (uploadMilliseconds !== undefined && (!Number.isSafeInteger(uploadMilliseconds) || uploadMilliseconds <= 0)) {
  throw Error("A positive upload timeout in milliseconds is required");
}
const retained = join(homedir(), ".rb/rc-bdc1");
const products = join(retained, "🧰️framework/🛍️products");
const { offloadCommandV1, openOffloadSessionV1 } = await import(join(products, "🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts"));
const { pluginWasmOptToolV1 } = await import(join(products, "💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🟦️.ts"));
const base = "semio_hub_remodel_component";
const core = join("/Volumes/SemioBuild/state/b/r/m/components/stages/transpile", "16283cbd55e8e19310b4402c8c3069571ca54a0a2cc9555f87008d2e149241cc", base + ".core.wasm");
const expectedCore = "92fe2ac478b11110b363741894d7be32a2cf835f3e64a3c503b3c791b871db9c";
const expectedBinary = "fa49ec32a92b72b368b66f8f19d84e9adffeef002449e6a07cd95a3ed2612b41";
const extent = (await stat(core)).size;

async function sha256(file: string): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(file)) hash.update(chunk);
  return hash.digest("hex");
}

if (extent !== 149703831 || await sha256(core) !== expectedCore) throw Error("Unexpected retained core");
const tool = pluginWasmOptToolV1({ repoRoot: retained, wasmOptBin: optimizer }, extent, base);
if (await sha256(tool.command) !== expectedBinary) throw Error("Unexpected optimizer binary");
await mkdir(root);
const output = join(root, "core.wasm");
const stop = new AbortController();
const cancel = () => stop.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);

async function uploadBufferedInput(signal: AbortSignal): Promise<boolean> {
  const session = await openOffloadSessionV1({ root, environment: process.env, signal });
  if ("decline" in session) {
    console.log(JSON.stringify({ operation: "buffered-input", reason: session.decline }));
    return false;
  }
  const content = session.content;
  const digest = { hash: expectedCore, size: extent };
  if (await content.has(session.instance, digest.hash, signal)) return true;
  const input = await readFile(core, { signal });
  if (input.length !== extent || createHash("sha256").update(input).digest("hex") !== expectedCore) {
    throw Error("Buffered input changed before upload");
  }
  try {
    await content.write(session.instance, digest, input, signal, "input");
    return await content.has(session.instance, digest.hash, signal);
  } catch (error) {
    console.log(JSON.stringify({ operation: "buffered-input", error: error instanceof Error ? error.name : "unknown" }));
    return false;
  }
}

try {
  if (process.env.SEMIO_REMODEL_OFFLOAD_BUFFERED_INPUT === "1") {
    const uploadSignal = AbortSignal.any([stop.signal, AbortSignal.timeout(uploadMilliseconds ?? 120000)]);
    if (!await uploadBufferedInput(uploadSignal)) throw Error("Buffered input did not reach the enrolled store");
    console.log(JSON.stringify({ operation: "buffered-input", inputPresent: true }));
  }
  const result = await offloadCommandV1({
    tool: { name: "wasm-opt", digest: expectedBinary },
    arguments: ["@root/in/core.wasm", ...tool.args, "-o", "@root/out/core.wasm"],
    inputs: new Map([["in/core.wasm", core]]),
    outputs: new Map([["out/core.wasm", output]]),
    root,
    environment: process.env,
    label: "wasm-opt " + base + "/" + base + ".core.wasm",
    key: null,
    peakMegabytes: 5337,
    ...(uploadMilliseconds === undefined ? {} : { ports: { uploadMilliseconds } }),
    signal: stop.signal,
    onStage: (stage: string) => console.log(JSON.stringify({ stage })),
  });
  if (result.kind !== "done") {
    console.log(JSON.stringify({ outcome: result.kind, reason: result.reason }));
    process.exitCode = 1;
  } else {
    if (await sha256(core) !== expectedCore) throw Error("Core changed during remote optimization");
    console.log(JSON.stringify({ outcome: result.kind, inputSha256: expectedCore, outputSha256: await sha256(output), outputBytes: (await stat(output)).size }));
  }
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
