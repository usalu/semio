import { randomUUID } from "node:crypto";
import { closeSync, openSync, readSync } from "node:fs";
import { mkdir, readFile, stat } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [cacheRoot, transpileDigest, binary, expectedBinary, receiptComponent] = Bun.argv.slice(2);
const workspace = process.cwd();
const os = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization";
const build = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const fromWorkspace = (path: string) => import(pathToFileURL(join(workspace, path)).href);
const [{ optimizeStageRequestV1, verifiedStageV1 }, { pluginCoreExtentV1, pluginWasmOptToolV1 }, { fileSha256V1, stageCacheV1, stageKeyDigestV1 }, { offloadCommandV1, openOffloadSessionV1 }, { connectGrpcV1 }, { fleetHeadersV1 }, { stageMemoryBytesV1 }] = await Promise.all([
  fromWorkspace(os + "/🚀️commands/🟦️.ts"),
  fromWorkspace(os + "/🪶️wasm-opt/🟦️.ts"),
  fromWorkspace("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts"),
  fromWorkspace(build + "/🌐️remote-execution/🚀️offload/🟦️.ts"),
  fromWorkspace(build + "/🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts"),
  fromWorkspace(build + "/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),
  fromWorkspace("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/🟦️.ts"),
]);

const base = "semio_hub_nest_component";
const coreName = base + ".core.wasm";
const transpiled = join(cacheRoot, "transpile", transpileDigest);
const core = join(transpiled, coreName);
const receipt = JSON.parse(await readFile(join(transpiled, "🧾️entry.json"), "utf8"));
const source = receipt.files.find((row: { path: string }) => row.path === coreName);
if (receipt.digest !== transpileDigest || stageKeyDigestV1(receipt.key) !== transpileDigest ||
    receipt.key.inputs.component !== receiptComponent || receipt.key.tools.base !== base ||
    !source || source.bytes !== (await stat(core)).size || source.sha256 !== await fileSha256V1(core)) {
  throw Error("The requested core differs from its retained transpile receipt");
}

const { command, args } = pluginWasmOptToolV1({ repoRoot: workspace, wasmOptBin: binary }, pluginCoreExtentV1(core), base);
const binaryDigest = await fileSha256V1(command);
if (binaryDigest !== expectedBinary) throw Error("The optimizer differs from the release tool");
const identity = Bun.spawnSync([command, "--version"], { cwd: workspace });
if (identity.exitCode !== 0) throw Error("The optimizer version could not be read");
const key = optimizeStageRequestV1(source.sha256, identity.stdout.toString().trim(), args, binaryDigest);

const scratch = resolve(import.meta.dir, "🗑️generated", "optimizer-fleet");
await mkdir(scratch, { recursive: true });
const controller = new AbortController();
process.once("SIGINT", () => controller.abort());
process.once("SIGTERM", () => controller.abort());
const signal = AbortSignal.any([controller.signal, AbortSignal.timeout(45 * 60_000)]);
const environment = { ...process.env, SEMIO_WORKSPACE_ROOT: workspace, SEMIO_OFFLOAD: "distribute" };
const cache = stageCacheV1(cacheRoot);
const output = join(scratch, stageKeyDigestV1(key).slice(0, 12));
const result = await cache.run(key, output, async (stage: string) => {
  const actionRoot = join(scratch, "action");
  const remote = await openOffloadSessionV1({ root: actionRoot, environment, signal });
  if ("decline" in remote || remote.executionAuth !== "fleet-submit") throw Error("The checkout has no authorized fleet submit session");
  const grpc = connectGrpcV1(remote.endpoint, {
    sign: (method: string, hash: string) => fleetHeadersV1(workspace, "submit", "execution", "POST", `http://x/${method}`, hash),
  });
  const digest = { hash: source.sha256, size_bytes: source.bytes };
  const call = { signal, timeoutMilliseconds: 10 * 60_000 };
  const resource = `${remote.instance}/uploads/${randomUUID()}/blobs/${digest.hash}/${digest.size_bytes}`;
  function* frames() {
    const file = openSync(core, "r");
    try {
      for (let offset = 0; offset < digest.size_bytes;) {
        signal.throwIfAborted();
        const bytes = Buffer.alloc(Math.min(1024 * 1024, digest.size_bytes - offset));
        if (readSync(file, bytes, 0, bytes.length, offset) !== bytes.length) throw Error("The core was truncated during upload");
        yield { resource_name: offset === 0 ? resource : "", write_offset: offset, data: bytes, finish_write: offset + bytes.length === digest.size_bytes };
        offset += bytes.length;
      }
    } finally { closeSync(file); }
  }
  try {
    const found = await grpc.unary("build.bazel.remote.execution.v2.ContentAddressableStorage/FindMissingBlobs", { instance_name: remote.instance, blob_digests: [digest] }, call);
    if (found.missing_blob_digests?.length) {
      console.log(`Uploading the verified ${digest.size_bytes}-byte core over fleet ByteStream`);
      const uploaded = await grpc.upload("google.bytestream.ByteStream/Write", frames(), call);
      if (Number(uploaded.committed_size) !== digest.size_bytes) throw Error("The fleet committed an incomplete core");
    }
  } finally { grpc.close(); }
  const outcome = await offloadCommandV1({
    tool: { name: "wasm-opt", digest: binaryDigest },
    arguments: ["@root/in/core.wasm", ...args, "-o", "@root/out/core.wasm"],
    inputs: new Map([["in/core.wasm", core]]),
    outputs: new Map([["out/core.wasm", join(stage, "core.wasm")]]),
    root: actionRoot,
    environment,
    label: `wasm-opt ${base}/${basename(core)}`,
    key: null,
    peakMegabytes: Math.max(6578, Math.ceil(stageMemoryBytesV1("optimize", source.bytes) / 2 ** 20)),
    signal,
    onStage: (state: string) => console.log(`Optimizer fleet action ${state}`),
  });
  if (outcome.kind !== "done") throw Error(`The fleet did not produce the optimizer stage (${outcome.reason} ${outcome.detail})`);
  if (source.sha256 !== await fileSha256V1(core)) throw Error("The transpiled core changed during optimization");
}, signal);
const verified = await verifiedStageV1(key, result, output, signal);
console.log(JSON.stringify({ cached: result.hit, input: source.sha256, digest: verified.digest, files: verified.files }));
