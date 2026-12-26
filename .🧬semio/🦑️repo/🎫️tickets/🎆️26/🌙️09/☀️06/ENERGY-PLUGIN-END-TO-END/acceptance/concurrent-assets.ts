/** 🪟️ Verifies that two cold tabs of one hosted release share the transfer of an immutable asset. */
import {strict as assert} from "node:assert";
import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {chromium} from "./site-context.ts";

const [folder] = process.argv.slice(2).map(path => resolve(path));
assert.ok(folder);
const release = JSON.parse(readFileSync(join(folder, "release.json"), "utf8")) as {trees: string[]};
const bundles = release.trees.find(tree => tree.startsWith("/🧶️bundles."));
assert.ok(bundles);
const {file, body, requests: expected} = fixture.concurrentAsset;
const asset = bundles + file;
const worker = Bun.file(join(folder, "storage-worker.js"));
const received = Promise.withResolvers<void>();
const send = Promise.withResolvers<void>();
let requests = 0;
const server = Bun.serve({hostname: "127.0.0.1", port: 0, async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  if (path === "/storage-worker.js") return new Response(worker, {headers: {"content-type": "text/javascript"}});
  if (path === asset) {
    requests++;
    received.resolve();
    await send.promise;
    return new Response(body, {headers: {"cache-control": "no-store"}});
  }
  return new Response("<!doctype html><title>Asset test</title>", {headers: {"content-type": "text/html"}});
}});

const browser = await chromium.launch({headless: true});
try {
  const session = await browser.newContext();
  const first = await session.newPage();
  await first.goto(server.url.href);
  await first.evaluate(() => navigator.serviceWorker.register("/storage-worker.js").then(() => null));
  await first.waitForFunction(() => Boolean(navigator.serviceWorker.controller));
  const second = await session.newPage();
  await second.goto(server.url.href);
  await second.waitForFunction(() => Boolean(navigator.serviceWorker.controller));
  const read = (page: typeof first) => page.evaluate(path => fetch(path, {cache: "no-store"}).then(reply => reply.text()), asset);
  const firstRead = read(first);
  try {
    await Promise.race([received.promise, new Promise<void>((_, reject) => setTimeout(() => reject(Error("the first request did not reach the host")), 4000))]);
    await second.evaluate(path => { Object.assign(window, {assetRead: fetch(path, {cache: "no-store"}).then(reply => reply.text())}); }, asset);
    await second.waitForTimeout(500);
  } finally { send.resolve(); }
  const secondRead = second.evaluate(() => (window as Window & {assetRead: Promise<string>}).assetRead);
  assert.deepEqual(await Promise.all([firstRead, secondRead]), [body, body]);
  assert.equal(requests, expected);
  assert.equal(await read(second), body);
  assert.equal(requests, expected, "the completed asset is cached");
  console.log("PASS both cold tabs read the same asset from a single host request");
} finally {
  await browser.close();
  await server.stop(true);
}
