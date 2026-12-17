import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { extname, join, resolve, sep } from "node:path";
import { rewritePreview2ShimImports } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { nativeTranspileArgsV1, nativeTranspileBinaryV1, PLUGIN_COMPONENT_IMPORT_MAPS_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/🟦️.ts";
import { rewriteJcoAsyncResultLiftingAt, rewriteJcoComponentFactoryAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites/🟦️.ts";
import { stripWasmDebugSectionsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const [action, input, argument, staging = "fresh-browser"] = process.argv.slice(2);
if (!/^[\w-]+$/u.test(staging)) throw Error("Staging directory must be a name within ticket output");
const modules = resolve(import.meta.dir, "🗑️generated", staging);
const component = "semio_hub_fem_component";
const folder = "🏗️fem";
const output = join(modules, folder);
const vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);
const prefix = "/🔌️plugin-modules/";

if (action === "stage" && input && argument) {
  const artifact = resolve(input);
  const packed = await readFile(resolve(argument, "🛂️.descriptor.semio"));
  const descriptor = finalizePluginDescriptor(packed, "fem");
  const parsed = JSON.parse(descriptor.json);
  const appIds = new Set<string>(parsed.manifest.apps.map((app: { id: string }) => app.id));
  const expected = ["2d", "3d"].flatMap(dimension => ["editor", "viewer"].map(role => `s.fem.fem${dimension}@1/*#${role}`));
  if (expected.some(id => !appIds.has(id))) throw Error("Component descriptor is missing a FEM editor or viewer");
  await mkdir(output, { recursive: true });
  ensurePreview2ShimVendorAt(vendor, root);
  const stripped = join(modules, "component.nodebug.wasm");
  await writeFile(stripped, stripWasmDebugSectionsV1(await readFile(artifact)));
  const binary = nativeTranspileBinaryV1(root, "prototype");
  const args = nativeTranspileArgsV1(stripped, output, component, PLUGIN_COMPONENT_IMPORT_MAPS_V1);
  const transpile = Bun.spawn([binary, ...args], { cwd: root, stdout: "inherit", stderr: "inherit" });
  const status = await transpile.exited;
  if (status !== 0) throw Error(`Native FEM transpiler exited with status ${status}`);
  const module = join(output, `${component}.js`);
  rewriteJcoAsyncResultLiftingAt(module);
  rewriteJcoComponentFactoryAt(module);
  rewritePreview2ShimImports(module, vendor);
  const sha256 = createHash("sha256");
  for await (const chunk of Bun.file(artifact).stream()) sha256.update(chunk);
  const wasmSha256 = sha256.digest("hex");
  await Promise.all([
    writeFile(join(output, "🌉️bridge.js"), pluginComponentBridgeSource(component, monolithicComponentTable(parsed, component))),
    writeFile(join(output, "🟨️.js"), hostShimSource()),
    writeFile(join(output, "🔣️.json"), descriptor.json),
    writeFile(join(output, "🛂️.descriptor.semio"), descriptor.pack),
  ]);
  await writeFile(join(output, "🧾️receipt.json"), JSON.stringify({ wasmSha256 }));
  console.log(wasmSha256);
} else if (action === "serve" && input && argument) {
  const upstream = new URL(input);
  if (upstream.hostname !== "127.0.0.1" || upstream.protocol !== "http:") throw Error("A local HTTP dev server is required");
  const types: Record<string, string> = { ".js": "text/javascript", ".json": "application/json", ".wasm": "application/wasm" };
  type SocketData = { url: string; protocols: string[]; pending: (string | Uint8Array)[]; upstream?: WebSocket };
  const server = Bun.serve<SocketData>({
    hostname: "127.0.0.1",
    port: Number(argument),
    idleTimeout: 120,
    async fetch(request, server) {
      const url = new URL(request.url);
      const path = decodeURIComponent(url.pathname);
      if (path.startsWith(`${prefix}${folder}/`) || path.startsWith(`${prefix}${PREVIEW2_VENDOR_RELATIVE}/`)) {
        const owner = path.startsWith(`${prefix}${folder}/`) ? output : vendor;
        const filename = resolve(modules, path.slice(prefix.length));
        if (!filename.startsWith(owner + sep)) return new Response(null, { status: 404 });
        const type = types[extname(filename)] ?? "application/octet-stream";
        const file = Bun.file(filename, { type });
        const diagnosticCore = process.env.FEM_DIAGNOSTIC_CORE;
        const served = diagnosticCore && filename === resolve(output, "semio_hub_fem_component.core.wasm") ? Bun.file(resolve(diagnosticCore), { type }) : file;
        if (await served.exists()) return new Response(served, { headers: { "cache-control": "no-store" } });
        return new Response(null, { status: 404 });
      }
      const destination = new URL(url.pathname + url.search, upstream);
      if (request.headers.get("upgrade")?.toLowerCase() === "websocket") {
        destination.protocol = "ws:";
        const protocols = request.headers.get("sec-websocket-protocol")?.split(/\s*,\s*/u) ?? [];
        const data = { url: destination.href, protocols, pending: [] };
        const headers = protocols[0] ? { "sec-websocket-protocol": protocols[0] } : undefined;
        return server.upgrade(request, { data, headers }) ? undefined : new Response(null, { status: 400 });
      }
      const headers = new Headers(request.headers);
      headers.delete("host");
      headers.delete("accept-encoding");
      const response = await fetch(destination, { method: request.method, headers, body: request.body, redirect: "manual" });
      const outputHeaders = new Headers(response.headers);
      outputHeaders.delete("content-encoding");
      outputHeaders.delete("content-length");
      return new Response(response.body, { status: response.status, headers: outputHeaders });
    },
    websocket: {
      open(peer) {
        const socket = new WebSocket(peer.data.url, peer.data.protocols);
        peer.data.upstream = socket;
        socket.binaryType = "arraybuffer";
        socket.addEventListener("open", () => {
          for (const message of peer.data.pending.splice(0)) socket.send(message);
        });
        socket.addEventListener("message", event => peer.send(event.data as string | ArrayBuffer));
        socket.addEventListener("close", () => peer.close());
        socket.addEventListener("error", () => peer.close(1011));
      },
      message(peer, message) {
        const socket = peer.data.upstream;
        if (socket?.readyState === WebSocket.OPEN) socket.send(message);
        else if (socket?.readyState === WebSocket.CONNECTING) peer.data.pending.push(message);
      },
      close(peer) {
        peer.data.upstream?.close();
      },
    },
  });
  console.log(server.url.href);
} else {
  throw Error("Use stage <component.wasm> <descriptor-directory> [staging-name] or serve <upstream-url> <port> [staging-name]");
}
