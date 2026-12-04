import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { mkdir, stat, writeFile } from "node:fs/promises";
import { createServer, request } from "node:http";
import { createConnection } from "node:net";
import { extname, join, resolve } from "node:path";
import { pipeline } from "node:stream";
import { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/../🛂️descriptor/🟦️.ts";
import { componentFileSha256, readVerifiedComponentInput } from "./exact-component-input.mjs";

const storage = process.env.FEM_PREVIEW_STORAGE ?? "fem-preview";
if (!/^[a-z0-9-]+$/u.test(storage)) throw new Error("Provide a preview directory name");
const preview = join(import.meta.dir, "🗑️generated", storage);
const output = join(preview, "🏗️fem");
const preview2Area = ["🪞️vendor", "🤝️bytecode-alliance", "🪟️preview2-shim"];
const vendor = join(preview, ...preview2Area);
const repository = resolve(import.meta.dir, "../../../../../../..");
const component = "semio_hub_fem_component";
const [mode, first, second] = process.argv.slice(2);
if (mode === "stage" && first && second) {
  assert.match(second, /^[a-z0-9-]+$/u, "Provide the component-emitted descriptor directory");
  const artifact = resolve(first);
  const emitted = await readVerifiedComponentInput(artifact, join(import.meta.dir, "🗑️generated", second));
  const descriptor = finalizePluginDescriptor(emitted.pack, "fem");
  const semantic = JSON.parse(descriptor.json);
  assert.deepEqual(semantic, JSON.parse(new TextDecoder().decode(emitted.json)));
  await mkdir(preview);
  await mkdir(output);
  ensurePreview2ShimVendorAt(vendor, repository);
  await transpilePluginComponentModulesAsync(artifact, output, component, { repoRoot: repository, mode: "prototype", preview2VendorDir: vendor });
  rewritePreview2ShimImports(join(output, component + ".js"), vendor);
  await Promise.all([
    writeFile(join(output, "🛂️.descriptor.semio"), descriptor.pack),
    writeFile(join(output, "🔣️.json"), descriptor.json),
    writeFile(join(output, "🌉️bridge.js"), pluginComponentBridgeSource(component, monolithicComponentTable(semantic, component))),
    writeFile(join(output, "🟨️.js"), hostShimSource()),
  ]);
  const [wasmSha256, descriptorSha256, coreSha256] = await Promise.all([
    componentFileSha256(artifact),
    componentFileSha256(join(output, "🛂️.descriptor.semio")),
    componentFileSha256(join(output, component + ".core.wasm")),
  ]);
  assert.equal(wasmSha256, emitted.identity.component, "FEM component changed while staging");
  assert.equal(descriptorSha256, emitted.identity.pack, "Canonical FEM descriptor differs from the emitted Pack");
  const identity = JSON.stringify({ wasmSha256, wasmBytes: (await stat(artifact)).size, descriptorSha256, coreSha256 });
  await writeFile(join(preview, "local-build.json"), identity + "\n");
  console.log(identity);
} else if (mode === "serve" && first && second) {
  const basePort = Number(first);
  const previewPort = Number(second);
  if ([basePort, previewPort].some(value => !Number.isInteger(value) || value < 1 || value > 65535) || basePort === previewPort) throw new Error("Provide two distinct loopback ports");
  const rendererDirectory = process.env.FEM_PREVIEW_WGPU_DIAGNOSTIC === "1" ? "wgpu-diagnostic" : "wgpu";
  const renderer = process.env.FEM_PREVIEW_WGPU === "1" ? join(import.meta.dir, "🗑️generated", rendererDirectory) : undefined;
  const managedPlugin = process.env.FEM_PREVIEW_MANAGED_PLUGIN === "1";
  const stage = managedPlugin ? undefined : await Bun.file(join(preview, "local-build.json")).json().catch(() => undefined);
  const stageDigests = [stage?.wasmSha256, stage?.descriptorSha256, stage?.coreSha256];
  const complete = stageDigests.every(value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value));
  const stagedIdentity = complete ? await Promise.all([
    componentFileSha256(join(output, "🛂️.descriptor.semio")),
    componentFileSha256(join(output, component + ".core.wasm")),
  ]).catch(() => undefined) : undefined;
  const localFemRoot = stagedIdentity && stagedIdentity[0] === stage.descriptorSha256 &&
    stagedIdentity[1] === stage.coreSha256 ? output : undefined;
  const contentTypes: Record<string, string> = { ".wasm": "application/wasm", ".js": "text/javascript", ".json": "application/json" };
  const server = createServer(async (incoming, outgoing) => {
    try {
      const url = new URL(incoming.url ?? "/", "http://127.0.0.1");
      const [, namespace, area, ...segments] = url.pathname.split("/").map(decodeURIComponent);
      const fem = !managedPlugin && namespace === "🔌️plugin-modules" && area === "🏗️fem";
      const shim = !managedPlugin && namespace === "🔌️plugin-modules" &&
        area === preview2Area[0] && segments[0] === preview2Area[1] && segments[1] === preview2Area[2];
      const localRoot = fem ? localFemRoot : shim ? localFemRoot && vendor :
        namespace === "renderer-modules" && area === "wgpu" ? renderer : undefined;
      const fileSegments = shim ? segments.slice(2) : segments;
      if (localRoot && fileSegments.every(segment => segment && segment !== "." && segment !== ".." && !/[\\/:\0]/u.test(segment))) {
        if (fem && segments.length === 1 && segments[0] === "🧾️receipt.json") {
          outgoing.writeHead(404, { "cache-control": "no-store" }).end();
          return;
        }
        const file = join(localRoot, ...fileSegments);
        const info = await stat(file).catch(() => undefined);
        if (info?.isFile() && (incoming.method === "GET" || incoming.method === "HEAD")) {
          outgoing.writeHead(200, {
            "content-type": contentTypes[extname(file)] ?? "application/octet-stream",
            "content-length": info.size,
            "cache-control": "no-store",
            "cross-origin-resource-policy": "same-origin",
          });
          if (incoming.method === "HEAD") outgoing.end();
          else pipeline(createReadStream(file), outgoing, () => {});
          return;
        }
      }
      if (fem || shim) {
        outgoing.writeHead(404, { "cache-control": "no-store" }).end();
        return;
      }
      const upstream = request({ hostname: "127.0.0.1", port: basePort, path: url.pathname + url.search, method: incoming.method, headers: { ...incoming.headers, host: "127.0.0.1:" + basePort } }, response => {
        outgoing.writeHead(response.statusCode ?? 502, response.headers);
        pipeline(response, outgoing, () => {});
      });
      upstream.on("error", () => { if (!outgoing.headersSent) outgoing.writeHead(502); outgoing.end(); });
      pipeline(incoming, upstream, () => {});
    } catch {
      outgoing.writeHead(400).end();
    }
  });
  server.on("upgrade", (incoming, client, head) => {
    const origin = incoming.headers.origin;
    const previewOrigins = [`http://127.0.0.1:${previewPort}`, `http://localhost:${previewPort}`];
    if (!origin || !previewOrigins.includes(origin) || origin !== `http://${incoming.headers.host}`) {
      client.destroy();
      return;
    }
    const peer = createConnection({ host: "127.0.0.1", port: basePort });
    const headers = [
      `${incoming.method} ${incoming.url} HTTP/${incoming.httpVersion}`,
      `Host: 127.0.0.1:${basePort}`,
      `Origin: http://127.0.0.1:${basePort}`,
    ];
    for (let index = 0; index < incoming.rawHeaders.length; index += 2) {
      const name = incoming.rawHeaders[index].toLowerCase();
      if (name !== "host" && name !== "origin") {
        headers.push(`${incoming.rawHeaders[index]}: ${incoming.rawHeaders[index + 1]}`);
      }
    }
    peer.once("connect", () => {
      peer.write(headers.join("\r\n") + "\r\n\r\n");
      peer.write(head);
      client.pipe(peer).pipe(client);
    });
    client.once("error", () => peer.destroy());
    client.once("close", () => peer.destroy());
    peer.once("error", () => client.destroy());
  });
  server.listen(previewPort, "127.0.0.1", () => console.log("FEM preview listening on loopback port " + previewPort));
} else {
  throw new Error("Use stage <component.wasm> <emitted descriptor directory> or serve <base port> <preview port>");
}
