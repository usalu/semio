import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { createServer } from "node:http";
import { gzipSync } from "node:zlib";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import forest from "./🔣️forest-mesh-delivery.json";

const origin = "http://127.0.0.1:19747";
const target = origin + forest.delivery;
const candidate = process.argv[2];
assert.ok(candidate, "Supply the Pages candidate containing the authored forest mesh");
const asset = await readFile(join(candidate, forest.delivery.slice(1)));
const output = await Bun.build({ entrypoints: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌐️http-mesh-transfer/🟦️.ts", fileURLToPath(import.meta.resolve("three/addons/loaders/GLTFLoader.js"))], target: "browser", format: "esm", splitting: false, naming: "[name].[ext]" });
assert.ok(output.success, output.logs.join("\n"));
const files = await Promise.all(output.outputs.map(async file => [file.path.split("/").at(-1)!, await file.text()] as const));
const scripts = new Map(files);
const transferModule = files.find(([name]) => name !== "GLTFLoader.js")?.[0];
assert.ok(transferModule);
const parserBuild = await Bun.build({ entrypoints: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌐️http-mesh-transfer/🧩️gltf/🟦️.ts"], target: "browser", format: "esm" });
assert.ok(parserBuild.success, parserBuild.logs.join("\n"));
scripts.set("parse-owned-gltf.js", await parserBuild.outputs[0]!.text());


const browser = await chromium.launch({ channel: "chrome" });
try {
 const page = await browser.newPage();
 const arrived = Promise.withResolvers<void>();
 const release = Promise.withResolvers<void>();
 let transfers = 0;
 let externalRequests = 0;
 const companions = new Map<string, number>();
 const releaseCompanions = Promise.withResolvers<void>();
 const png = new PNG({ width: 1, height: 1 });
 png.data.set([114, 132, 203, 255]);
 const imageBytes = PNG.sync.write(png);
 const vertices = Buffer.alloc(36);
 [0, 0, 0, 1, 0, 0, 0, 1, 0].forEach((value, index) => vertices.writeFloatLE(value, index * 4));
 const gltf = {
  asset: { version: "2.0" },
  scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
  meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
  accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }],
  bufferViews: [{ buffer: 0, byteLength: vertices.length, target: 34962 }],
  buffers: [{ byteLength: vertices.length, uri: "triangle.bin" }],
 };
 const withTexture = {
  ...gltf,
  meshes: [{ primitives: [{ attributes: { POSITION: 0 }, material: 0 }] }],
  materials: [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 } } }],
  textures: [{ source: 0 }],
  images: [{ uri: "surface.png" }],
 };
 await page.route(origin + "/**", async route => {
  const request = new URL(route.request().url());
  const path = decodeURIComponent(request.pathname);
  const script = scripts.get(path.slice(1));
  if (script) await route.fulfill({ contentType: "text/javascript", body: script });
  else if (path === forest.delivery) {
   if (++transfers === 1) {
    arrived.resolve();
    await release.promise;
    await route.abort().catch(() => undefined);
   } else await route.fulfill({ contentType: "model/gltf-binary", body: asset });
  } else if (path === "/shared/a.gltf" || path === "/shared/b.gltf") {
   await route.fulfill({ contentType: "model/gltf+json", body: JSON.stringify(withTexture) });
  } else if (path === "/shared/triangle.bin" || path === "/shared/surface.png") {
   const attempt = (companions.get(path) ?? 0) + 1;
   companions.set(path, attempt);
   if (attempt === 1) {
    await releaseCompanions.promise;
    await route.abort().catch(() => undefined);
   } else await route.fulfill({ contentType: path.endsWith(".png") ? "image/png" : "application/octet-stream", body: path.endsWith(".png") ? imageBytes : vertices });
  } else if (path === "/models/triangle.gltf") {
   await route.fulfill({ contentType: "model/gltf+json", body: JSON.stringify(gltf) });
  } else if (path === "/models/triangle.bin") {
   externalRequests++;
   await route.fulfill({ contentType: "application/octet-stream", body: vertices });
  } else await route.fulfill({ contentType: "text/html", body: "<!doctype html><main></main>" });
 });
 await page.goto(origin);
 await page.evaluate(async ({ path, url }) => {
  const { worldHttpMeshTransfers, httpWorldMeshUrl } = await import("/" + path);
  const evicted: string[] = [];
  const broker = worldHttpMeshTransfers((key: string) => evicted.push(key));
  const canonical = httpWorldMeshUrl(url, location.href);
  if (!canonical) throw new Error("Missing HTTP cache key");
  const exits = [broker.retain(canonical), broker.retain(canonical)];
  const pending = broker.load(canonical);
  if (pending !== broker.load(canonical)) throw new Error("Concurrent requests must share a body");
  const failure = pending.catch((error: Error) => error.name);
  Object.assign(window, { httpFixture: { broker, evicted, exits, failure, canonical } });
 }, { path: transferModule, url: new URL(target).pathname + "#fallback" });
 let timer: ReturnType<typeof setTimeout>;
 try {
  await Promise.race([arrived.promise, new Promise<never>((_, reject) => {
   timer = setTimeout(() => reject(new Error("Chromium did not request the mesh")), 8000);
  })]);
 } finally { clearTimeout(timer!); }
 const cancelled = page.waitForEvent("requestfailed", { predicate: req => req.url() === new URL(target).href, timeout: 8000 });
 const first = await page.evaluate(async () => {
  const state = (window as any).httpFixture;
  state.exits[0]();
  await Promise.resolve();
  return { evictions: state.evicted.length, finished: performance.getEntriesByName(state.canonical, "resource").length };
 });
 assert.deepEqual(first, { evictions: 0, finished: 0 });
 await page.evaluate(() => (window as any).httpFixture.exits[1]());
 assert.match((await cancelled).failure()?.errorText ?? "", /ERR_ABORTED/);
 release.resolve();

 const result = await page.evaluate(async () => {
  const { GLTFLoader } = await import("/GLTFLoader.js");
  const state = (window as any).httpFixture;
  const abort = await state.failure;
  const keep = state.broker.retain(state.canonical);
  const recovered = await state.broker.load(state.canonical);
  const forest = await new GLTFLoader().parseAsync(recovered.body, recovered.baseUrl);
  keep();
  const externalUrl = new URL("/models/triangle.gltf", location.href).href;
  const external = await state.broker.load(externalUrl);
  const triangle = await new GLTFLoader().parseAsync(external.body, external.baseUrl);
  let faces = 0;
  forest.scene.traverse((node: any) => { if (node.isMesh) faces += (node.geometry.index?.count ?? 0) / 3; });
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", recovered.body));
  const sha256 = Array.from(digest, octet => octet.toString(16).padStart(2, "0")).join("");
  return { abort, evictions: state.evicted, length: recovered.body.byteLength, faces, sha256, positions: triangle.scene.children[0].geometry.attributes.position.count };
 });
 assert.equal(result.abort, "AbortError");
 assert.deepEqual(result.evictions, [new URL(target).href]);
 assert.equal(result.length, asset.length);
 assert.equal(result.sha256, createHash("sha256").update(asset).digest("hex"));
 assert.ok(result.faces > 0);
 assert.equal(result.positions, 3);
 assert.equal(externalRequests, 1);
 assert.equal(transfers, 2);
 const shared = [origin + "/shared/triangle.bin", origin + "/shared/surface.png"];
 const stopped = shared.map(url => page.waitForEvent("requestfailed", {
  predicate: request => request.url() === url, timeout: 12_000,
 }));
 await page.evaluate(async path => {
  const { ownedWorldMeshRequests, readWorldMeshDependency, worldHttpMeshTransfers } = await import("/" + path);
  const { parseWorldGlb } = await import("/parse-owned-gltf.js");
  const { GLTFLoader } = await import("/GLTFLoader.js");
  const bodies = worldHttpMeshTransfers();
  const used: string[] = [];
  const assets = ownedWorldMeshRequests(async (asset: string, signal: AbortSignal) => {
   const read = (dependency: string) => {
    used.push(asset + " " + dependency);
    return readWorldMeshDependency(bodies, dependency, signal);
   };
   const parsed = await parseWorldGlb(new GLTFLoader(), await read(asset), read, signal);
   signal.throwIfAborted();
   return parsed;
  });
  const a = new URL("/shared/a.gltf", location.href).href;
  const b = new URL("/shared/b.gltf", location.href).href;
  const release = [assets.retain(a), assets.retain(b)];
  const failures = [a, b].map(url => assets.load(url).then(() => false, () => true));
  Object.assign(window, { companionFixture: { release, failures, assets, used, b } });
 }, transferModule);
 await page.waitForFunction(() => (window as any).companionFixture?.used.length === 6, { timeout: 8000 });
 await page.evaluate(async () => {
  const state = (window as any).companionFixture;
  state.release[0]();
  if (!await state.failures[0]) throw new Error("The first decoder did not cancel");
 });
 assert.deepEqual([...companions.values()], [1, 1]);
 await page.evaluate(() => (window as any).companionFixture.release[1]());
 for (const failed of await Promise.all(stopped)) assert.match(failed.failure()?.errorText ?? "", /ERR_ABORTED/);
 releaseCompanions.resolve();
 const companionResult = await page.evaluate(async () => {
  const { assets, b } = (window as any).companionFixture;
  const done = assets.retain(b);
  try {
   const loaded = await assets.load(b);
   const mesh = loaded.scene.children[0];
   return { positions: mesh.geometry.attributes.position.count, textureWidth: mesh.material.map.image.width };
  } finally { done(); }
 });
 assert.deepEqual(companionResult, { positions: 3, textureWidth: 1 });
 assert.deepEqual([...companions.values()], [2, 2]);
 console.log("Chromium preserved shared buffer and texture transfers until both World decoders stopped, then decoded both on retry");

 console.log(JSON.stringify({ meshBytes: result.length, faces: result.faces, aborted: result.abort, sharedEvictions: result.evictions.length, externalRequests }));
 const finishBody = Promise.withResolvers<void>();
 const failedBodyClosed = Promise.withResolvers<void>();
 const chunk = 256;
 const compressed = gzipSync(asset);
 const large = Buffer.concat(Array.from({ length: 10 }, () => asset));
 const server = createServer((request, response) => {
  const script = scripts.get(decodeURIComponent(request.url ?? "").slice(1));
  if (script) response.writeHead(200, { "content-type": "text/javascript" }).end(script);
  else if (request.url === "/model.glb") {
   response.writeHead(200, { "content-type": "model/gltf-binary", "content-length": asset.length });
   response.write(asset.subarray(0, chunk));
   void finishBody.promise.then(() => response.end(asset.subarray(chunk)));
  } else if (request.url === "/large.bin") {
   response.writeHead(200, { "content-length": large.length }).end(large);
  } else if (request.url === "/unavailable.glb") {
   response.on("close", failedBodyClosed.resolve);
   response.writeHead(503, { "content-length": 8 * 1024 * 1024, "cache-control": "no-store" });
   response.write("Temporarily unavailable");
  } else if (request.url === "/encoded.glb") {
   response.writeHead(200, { "content-encoding": "gzip", "content-length": compressed.length });
   response.write(compressed.subarray(0, chunk));
   void finishBody.promise.then(() => response.end(compressed.subarray(chunk)));
  } else response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><main></main>");
 });
 await new Promise<void>(ready => server.listen(0, "127.0.0.1", ready));
 try {
  const address = server.address();
  assert.ok(address && typeof address !== "string");
  const streamPage = await browser.newPage();
  await streamPage.goto(`http://127.0.0.1:${address.port}/`);
  await streamPage.evaluate(async path => {
   const { worldHttpMeshTransfers } = await import("/" + path);
   const transferLengths: number[] = [];
   const originalTransfer = ArrayBuffer.prototype.transferToFixedLength;
   ArrayBuffer.prototype.transferToFixedLength = function (length?: number) {
    transferLengths.push(length ?? this.byteLength);
    return originalTransfer.call(this, length);
   };
   const transport = worldHttpMeshTransfers();
   const known = new URL("/model.glb", location.href).href;
   const encoded = new URL("/encoded.glb", location.href).href;
   Object.assign(window, { streamFixture: {
    transport, known, encoded, transferLengths,
    result: Promise.all([transport.load(known), transport.load(encoded)]),
   } });
  }, transferModule);
  await streamPage.waitForFunction(count => {
   const state = (window as any).streamFixture;
   return state.transport.progress(state.known)?.read === count;
  }, chunk, { timeout: 8000 });
  const active = await streamPage.evaluate(() => {
   const { transport, known, encoded } = (window as any).streamFixture;
   return { progress: transport.progress(known), encoded: transport.progress(encoded) };
  });
  assert.equal(active.encoded, undefined);
  assert.equal(active.progress.read, chunk);
  assert.equal(active.progress.total, asset.length);
  finishBody.resolve();
  const lengths = await streamPage.evaluate(async () => {
   const { transport, known, result } = (window as any).streamFixture;
   return { lengths: (await result).map((body: any) => body.body.byteLength), finished: transport.progress(known) };
  });
  assert.deepEqual(lengths.lengths, [asset.length, asset.length]);
  assert.equal(lengths.finished, undefined);
  const larger = await streamPage.evaluate(async path => {
   const { transport, transferLengths } = (window as any).streamFixture;
   const body = await transport.load(new URL("/large.bin", location.href).href);
   const length = body.body.byteLength;
   const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", body.body));
   const hash = Array.from(digest, octet => octet.toString(16).padStart(2, "0")).join("");
   const { worldHttpMeshTransfers } = await import("/" + path);
   const oversized = worldHttpMeshTransfers(undefined, async () => {
    const stream = new ReadableStream<Uint8Array>({
     start(controller) {
      controller.enqueue(Uint8Array.from([1, 2]));
      controller.enqueue(Uint8Array.from([3, 4, 5]));
      controller.close();
     },
    });
    return new Response(stream, { headers: { "content-length": "3" } });
   });
   const actual = await oversized.load(new URL("/mismatch.bin", location.href).href);
   return { length, hash, transferLengths, mismatch: [...new Uint8Array(actual.body)] };
  }, transferModule);
  assert.equal(larger.length, large.length);
  assert.equal(larger.hash, createHash("sha256").update(large).digest("hex"));
  assert.deepEqual(larger.transferLengths, [asset.length, large.length]);
  assert.deepEqual(larger.mismatch, [1, 2, 3, 4, 5]);
  const outcome = await streamPage.evaluate(async () => {
   const { transport } = (window as any).streamFixture;
   const url = new URL("/unavailable.glb", location.href).href;
   try {
    await transport.load(url);
   } catch (error) {
    return { error: (error as Error).message, progress: transport.progress(url) };
   }
  });
  assert.deepEqual(outcome, { error: "Mesh request failed (503)", progress: undefined });
  try {
   await Promise.race([failedBodyClosed.promise, new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error("Chromium left the rejected mesh response open")), 4000);
   })]);
  } finally { clearTimeout(timer!); }
  await streamPage.close();
  console.log("Chromium released an unfinished 503 response body without waiting for its bytes");
  console.log("Chromium preserved large and mismatched bodies, transferred known buffers directly, and withheld misleading encoded totals");
 } finally {
  finishBody.resolve();
  server.closeAllConnections();
  await new Promise<void>(resolve => server.close(() => resolve()));
 }

} finally {
 await browser.close();
}
