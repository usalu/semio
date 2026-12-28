/** 🪟️ Exercises startup cancellation while a second tab requests the same immutable bytes. */
import {strict as assert} from "node:assert";
import {join, resolve} from "node:path";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {chromium} from "./site-context.ts";

const [site] = process.argv.slice(2);
assert.ok(site, "Expected the Pages directory with a built worker");
const folder = resolve(site), release = await Bun.file(join(folder, "release.json")).json() as {trees: string[]};
const tree = release.trees.find(name => name.startsWith("/🧶️bundles."));
assert.ok(tree);
const worker = Bun.file(join(folder, "storage-worker.js"));
const {file, body} = fixture.concurrentAsset;
const asset = tree + file;
type SharedRead = { read: Promise<string>; stop: AbortController };

const browser = await chromium.launch({headless: true});
try {
  for (const {cancelled, requests: expected} of fixture.concurrentCancellation) {
    let requests = 0;
    const firstChunk = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    const server = Bun.serve({hostname: "127.0.0.1", port: 0, async fetch(request) {
      const path = decodeURIComponent(new URL(request.url).pathname);
      if (path === "/storage-worker.js") return new Response(worker, {headers: {"content-type": "text/javascript"}});
      if (path !== asset) return new Response("<!doctype html><title>Asset cancellation</title>", {headers: {"content-type": "text/html"}});
      if (++requests > 1) return new Response(body);
      const bytes = new TextEncoder().encode(body);
      return new Response(new ReadableStream({
        async start(stream) {
          stream.enqueue(bytes.subarray(0, 4));
          firstChunk.resolve();
          await finish.promise;
          try {stream.enqueue(bytes.subarray(4)); stream.close();} catch (error) {if (!(error instanceof TypeError)) throw error;}
        },
      }));
    }});
    const context = await browser.newContext();
    try {
      const prepare = async () => {
        const page = await context.newPage();
        await page.goto(server.url.href);
        await page.evaluate(() => navigator.serviceWorker.register("/storage-worker.js").then(() => null));
        await page.waitForFunction(() => Boolean(navigator.serviceWorker.controller));
        return page;
      };
      const leader = await prepare(), follower = await prepare();
      const read = (page: typeof leader, downloadId: string) => page.evaluate(({asset, downloadId}) => {
        const stop = new AbortController();
        const read = fetch(asset, {headers: {"x-semio-startup": downloadId}, cache: "no-store", signal: AbortSignal.any([stop.signal, AbortSignal.timeout(10_000)])}).then(reply => reply.text(), error => error.name as string).catch(error => error.name as string);
        Object.assign(window, {sharedRead: {read, stop}});
      }, {asset, downloadId});
      await read(leader, "leader");
      await Promise.race([firstChunk.promise, new Promise<void>((_, reject) => setTimeout(() => reject(Error("The first request did not reach the host")), 4000))]);
      const secondRequest = follower.waitForRequest(request => decodeURIComponent(new URL(request.url()).pathname) === asset, {timeout: 4000});
      await read(follower, "follower");
      await secondRequest;
      assert.equal(requests, 1);
      const stopped = cancelled === "leader" ? leader : follower, continuing = stopped === leader ? follower : leader;
      await stopped.evaluate(downloadId => {
        (window as Window & {sharedRead: SharedRead}).sharedRead.stop.abort();
        navigator.serviceWorker.controller!.postMessage({type: "semio.startup-cancel", downloadId});
      }, cancelled);
      assert.equal(await stopped.evaluate(() => (window as Window & {sharedRead: SharedRead}).sharedRead.read), "AbortError");
      if (cancelled === "follower") finish.resolve();
      assert.equal(await continuing.evaluate(() => (window as Window & {sharedRead: SharedRead}).sharedRead.read), body);
      assert.equal(requests, expected);
      assert.equal(await stopped.evaluate(asset => fetch(asset, {cache: "no-store"}).then(reply => reply.text()), asset), body);
      assert.equal(requests, expected, "the completed transfer is cached across tabs");
      console.log(`PASS cancelling the ${cancelled} preserves the other tab's exact bytes and cache`);
    } finally {
      finish.resolve();
      await context.close();
      await server.stop(true);
    }
  }
} finally {
  await browser.close();
}
