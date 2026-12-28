/** 🧾️ Exercises exact document writes across client conflict and worker replacement. */
import {strict as assert} from "node:assert";
import {join, resolve} from "node:path";
import {runInNewContext} from "node:vm";
import {blake3} from "@noble/hashes/blake3.js";
import type {Page} from "playwright";
import {repo} from "./site-context.ts";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {PLUGIN_WORKER_CAPABILITY_V1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";
import fixture from "./storage-ownership.json";

const [site, previous] = process.argv.slice(2);
assert.ok(site, "Expected the Pages directory with a built worker");
const worker = Bun.file(join(resolve(site), "storage-worker.js"));
const oldWorker = previous && Bun.file(join(resolve(previous), "storage-worker.js"));
const listeners: Record<string, (event: any) => void> = {};
runInNewContext(await worker.text(), {addEventListener: (name: string, handler: (event: any) => void) => {listeners[name] = handler;}, location: {origin: "http://localhost"}, console, URL, TextEncoder, TextDecoder, Uint8Array, Uint32Array, AbortController, Response, Request, Headers, crypto});
let capabilityReply: unknown;
listeners.message?.({data: PLUGIN_WORKER_CAPABILITY_V1, ports: [{postMessage: (value: unknown) => {capabilityReply = value;}}]});
assert.equal(capabilityReply, true, "Candidate worker does not answer the current plugin-store capability; rebuild the scratch worker from current source");
const documentQuery = new URLSearchParams({uri: fixture.uri, documentId: fixture.documentId});
const documentPath = `/semio-backbone?${documentQuery}`;
const rawPath = `/semio-documents/raw?${documentQuery}`;
const {picture} = fixture, pictureHash = Buffer.from(blake3(Buffer.from(picture.body))).toString("hex");
const picturePath = `/semio-blob/${pictureHash}`;
const storePicture = `/semio-blob?${new URLSearchParams({hash: pictureHash, mediaType: picture.mediaType})}`;
const server = Bun.serve({hostname: "127.0.0.1", port: 0, fetch(request) {
  const {pathname, searchParams} = new URL(request.url);
  if (pathname === "/storage-worker.js") return new Response(searchParams.get("release") === "previous" && oldWorker ? oldWorker : worker, {headers: {"content-type": "text/javascript"}});
  if (pathname === "/store/tab" || pathname === "/handover") return new Response("<!doctype html><title>Document custody</title>", {headers: {"content-type": "text/html"}});
  return new Response("Request was not handled by the worker", {status: 404});
}});
const browserName = process.env.ENERGY_BROWSER ?? "chromium";
assert.ok(browserName === "chromium" || browserName === "webkit", `Unsupported storage test browser ${browserName}`);
const browser = await (await loadPlaywrightV1(repo))[browserName].launch({headless: true});
try {
  const profile = await browser.newContext();
  const observer = await profile.newPage();
  await observer.goto(new URL("/handover", server.url).href);
  const tab = async () => {
    const page = await profile.newPage();
    await page.goto(new URL("/store/tab", server.url).href);
    return page;
  };
  const register = async (page: Page, release: string, type: WorkerType = "module") => {
    await page.evaluate(({release, type}) => navigator.serviceWorker.register(`/storage-worker.js?release=${release}`, {scope: "/store/", type}).then(() => null), {release, type});
  };
  const controls = async (page: Page, release: string) => {
    await page.waitForFunction(release => new URL(navigator.serviceWorker.controller?.scriptURL ?? location.href).searchParams.get("release") === release, release);
  };
  const waits = async (page: Page, previous: string, next: string) => page.waitForFunction(async ({previous, next}) => {
    const release = (worker?: ServiceWorker | null) => new URL(worker?.scriptURL ?? location.href).searchParams.get("release");
    return release(navigator.serviceWorker.controller) === previous && release((await navigator.serviceWorker.getRegistration())?.waiting) === next;
  }, {previous, next});
  const active = async (release: string) => observer.waitForFunction(async release => {
    const worker = (await navigator.serviceWorker.getRegistration("/store/tab"))?.active;
    return worker?.state === "activated" && new URL(worker.scriptURL).searchParams.get("release") === release;
  }, release);
  const access = (page: Page, method: string, body?: string, path = documentPath) => page.evaluate(async ({method, body, path}) => {
    const response = await fetch(path, {method, body});
    return {status: response.status, text: await response.text()};
  }, {method, body, path});

  let first = await tab();
  const initialRelease = oldWorker ? "previous" : "first";
  await register(first, initialRelease);
  await controls(first, initialRelease);
  let second = await tab();
  assert.equal((await access(first, "PUT", fixture.opening)).status, 200);
  const savedPicture = await access(first, "PUT", picture.body, storePicture);
  assert.equal(savedPicture.status, 200);
  assert.deepEqual(JSON.parse(savedPicture.text), {hash: pictureHash});
  if (oldWorker) {
    await register(second, "first");
    await waits(second, "previous", "first");
    assert.equal((await access(first, "GET")).text, fixture.opening);
    assert.equal((await access(first, "PUT", fixture.heldUpgrade)).status, 200);
    assert.equal((await access(first, "GET", undefined, rawPath)).text, fixture.heldUpgrade);
    await Promise.all([first.close(), second.close()]);
    await active("first");
    first = await tab();
    await controls(first, "first");
    second = await tab();
    assert.equal((await access(first, "GET", undefined, rawPath)).text, fixture.heldUpgrade);
    console.log("PASS deployment waits for open tabs and preserves an edit saved during the wait");
  }
  const rendered = await second.evaluate(async path => {
    const response = await fetch(path);
    const image = new Image();
    image.src = path;
    await image.decode();
    return {status: response.status, mediaType: response.headers.get("content-type"), body: await response.text(), width: image.naturalWidth, height: image.naturalHeight};
  }, picturePath);
  assert.deepEqual(rendered, {status: 200, ...picture});
  console.log("PASS preview retains its exact content, media type and intrinsic size after worker replacement");
  assert.equal(await second.evaluate(capability => new Promise<boolean>(resolve => {
    const channel = new MessageChannel();
    const finish = (supported: boolean) => {clearTimeout(timer); channel.port1.close(); resolve(supported);};
    const timer = setTimeout(() => finish(false), 2000);
    channel.port1.onmessage = event => finish(event.data === true);
    navigator.serviceWorker.controller?.postMessage(capability, [channel.port2]);
  }), PLUGIN_WORKER_CAPABILITY_V1), true);
  console.log("PASS the same controlling worker recognizes the browser plugin store capability");
  const opening = oldWorker ? fixture.heldUpgrade : fixture.opening;
  assert.equal((await access(first, "GET")).text, opening);
  assert.equal((await access(second, "GET")).text, opening);
  assert.equal((await access(second, "PUT", fixture.otherTab)).status, 200);
  assert.deepEqual(await access(first, "PUT", fixture.staleTab), {status: 409, text: '{"code":"document.changed"}'});
  assert.equal((await access(first, "GET", undefined, rawPath)).text, fixture.otherTab);
  console.log("PASS stale tab cannot replace the other tab's exact saved bytes");

  const closed = await tab();
  assert.equal((await access(closed, "GET")).text, fixture.otherTab);
  await closed.close();
  await register(second, "second", "classic");
  await waits(second, "first", "second");
  await Promise.all([first.close(), second.close()]);
  await active("second");
  first = await tab();
  await controls(first, "second");
  second = await tab();
  assert.equal((await access(first, "GET")).text, fixture.otherTab);
  assert.equal((await access(second, "GET")).text, fixture.otherTab);
  assert.equal((await access(second, "PUT", fixture.afterRestart)).status, 200);
  assert.equal((await access(second, "GET", undefined, rawPath)).text, fixture.afterRestart);
  assert.equal((await access(first, "PUT", fixture.staleTab)).status, 409);
  console.log("PASS the classic worker restart restores the exact head and still rejects a stale write");
  await second.waitForFunction(async () => {
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open("semio-site");
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    try {
      return await new Promise<boolean>((resolve, reject) => {
        const request = database.transaction("observations").objectStore("observations").count();
        request.onsuccess = () => resolve(request.result === 2);
        request.onerror = () => reject(request.error);
      });
    } finally {database.close();}
  });
  console.log("PASS closed tab revision observations are collected after worker replacement");
} finally {
  await browser.close();
  await server.stop(true);
}
