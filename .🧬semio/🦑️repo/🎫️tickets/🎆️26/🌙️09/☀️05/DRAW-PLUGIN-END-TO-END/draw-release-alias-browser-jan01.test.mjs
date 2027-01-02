/** 🌐️ Exercises alias recovery through Chromium and native CacheStorage. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { chromium, webkit } from "playwright";

const distribution = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/", import.meta.url);
const script = await readFile(new URL("🪣️fill/🟨️.js", distribution));
const fixture = JSON.parse(await readFile(new URL("📴️offline/🧪️tests/release-aliases.json", distribution), "utf8"));
const paths = fixture.paths.slice(0, 2);
const digest = createHash("sha256").update(fixture.body).digest("hex");
const files = paths.map(path => ({ path, bytes: Buffer.byteLength(fixture.body), sha256: digest }));

test("the browser caches a verified sibling after a transient fault without retrying a throttled path", { timeout: 25000 }, async () => {
  const transfers = [];
  let refusal = 503;
  const server = createServer((request, response) => {
    const send = (type, body) => response.writeHead(200, {
      "Content-Type": type, "Content-Length": Buffer.byteLength(body), "Cache-Control": "no-store",
    }).end(body);
    if (request.url === "/") return send("text/html", "<!doctype html><title>Draw transfer probe</title>");
    if (request.url === "/fill.js") return send("application/javascript", script);
    const path = request.url.slice(1);
    if (!paths.includes(path)) return response.writeHead(404).end();
    transfers.push(path);
    if (path === paths[0]) return response.writeHead(refusal, { "Content-Length": "0" }).end();
    send("text/html", fixture.body);
  });

  let browser;
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    browser = await chromium.launch({ channel: "chrome", timeout: 12000 });
    const page = await browser.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/`, { timeout: 10000 });
    const run = name => page.evaluate(async ({ name, files, digest }) => {
      const { fillReleaseV1 } = await import(location.origin + "/fill.js");
      const store = await caches.open(name);
      const key = new URL("__semio/" + digest + "/" + files[0].bytes, location.href);
      try {
        await fillReleaseV1({ files }, { base: location.href, store });
      } catch (error) {
        return { error: error.message, cached: Boolean(await store.match(key)) };
      }
      return { cached: await (await store.match(key)).text() };
    }, { name, files, digest });
    assert.deepEqual(await run("temporary"), { cached: fixture.body });
    assert.deepEqual(transfers, paths);
    refusal = 429;
    transfers.length = 0;
    assert.deepEqual(await run("throttled"), { error: "release.fetch-failed 429 " + paths[0], cached: false });
    assert.deepEqual(transfers, paths.slice(0, 1));
  } finally {
    try { await browser?.close(); } finally { server.close(); }
  }
});


for (const engine of [chromium, webkit]) {
  test(`${engine.name()} reuses a verified alias during a pending CacheStorage write`, { timeout: 18000 }, async () => {
    const aliases = fixture.verifiedOverlap.map(alias => ({ ...alias, bytes: Buffer.byteLength(fixture.body), sha256: digest }));
    const transfers = [];
    const server = createServer((request, response) => {
      const send = (type, body) => response.writeHead(200, {
        "Content-Type": type, "Content-Length": Buffer.byteLength(body), "Cache-Control": "no-store",
      }).end(body);
      if (request.url === "/") return send("text/html", "<!doctype html><title>Draw transfer probe</title>");
      if (request.url === "/fill.js") return send("application/javascript", script);
      const path = request.url.slice(1);
      if (!aliases.some(alias => alias.path === path)) return response.writeHead(404).end();
      transfers.push(path);
      send("application/octet-stream", fixture.body);
    });

    let browser;
    try {
      server.listen(0, "127.0.0.1");
      await once(server, "listening");
      browser = await engine.launch({ timeout: 10000, ...(engine === chromium ? { channel: "chrome" } : {}) });
      const page = await browser.newPage();
      await page.goto(`http://127.0.0.1:${server.address().port}/`);
      const result = await page.evaluate(async ({ aliases, digest }) => {
        const { fillReleaseV1 } = await import(location.origin + "/fill.js");
        const cache = await caches.open("alias-overlap");
        const key = new URL("__semio/" + digest + "/" + aliases[0].bytes, location.href);
        const flights = new Map(), controller = new AbortController();
        const started = Promise.withResolvers(), resume = Promise.withResolvers(), ready = Promise.withResolvers();
        let writes = 0;
        const store = {
          match: key => cache.match(key),
          async put(key, response) {
            writes++;
            started.resolve();
            await resume.promise;
            await cache.put(key, response);
          },
        };
        const options = { base: location.href, store, flights };
        const first = fillReleaseV1({ files: [aliases[0]] }, { ...options, signal: controller.signal }).catch(error => error.name);
        await started.promise;
        const second = fillReleaseV1({ files: [aliases[1]] }, {
          ...options, onAvailable: (_file, factory) => ready.resolve(factory),
        });
        try {
          const fresh = await ready.promise;
          controller.abort();
          const response = fresh();
          return { first: await first, text: await response.text(), mime: response.headers.get("content-type"),
            prewrite: !!await cache.match(key), writes };
        } finally {
          resume.resolve();
          await second;
          if (!await cache.match(key)) throw Error("The shared body was not cached");
        }
      }, { aliases, digest });
      assert.deepEqual(result, { first: "AbortError", text: fixture.body, mime: aliases[1].mime, prewrite: false, writes: 1 });
      assert.deepEqual(transfers, [aliases[0].path]);
    } finally {
      try { await browser?.close(); } finally { server.close(); }
    }
  });
}


for (const engine of [chromium, webkit]) {
  test(`${engine.name()} reuses decoded bytes across two differently packed releases`, { timeout: 18000 }, async () => {
    const original = Buffer.from(fixture.body);
    const packed = [gzipSync(original, { level: 1 }), gzipSync(original, { level: 9 })];
    const representations = packed.map((bytes, index) => ({
      path: `generation-${index}.gz.bin`,
      bytes: bytes.length,
      sha256: createHash("sha256").update(bytes).digest("hex"),
      content: { sha256: digest, bytes: original.length },
    }));
    assert.notEqual(representations[0].sha256, representations[1].sha256);
    const requests = [];
    const server = createServer((request, response) => {
      const send = (type, body, extra) => response.writeHead(200, {
        "Content-Type": type, "Content-Length": Buffer.byteLength(body), "Cache-Control": "no-store", ...extra,
      }).end(body);
      if (request.url === "/") return send("text/html", "<!doctype html><title>Draw representation probe</title>");
      if (request.url === "/fill.js") return send("application/javascript", script);
      const path = request.url.slice(1);
      const index = representations.findIndex(file => file.path === path);
      if (index < 0) return response.writeHead(404).end();
      requests.push(path);
      send("application/octet-stream", packed[index], { "Content-Encoding": "gzip" });
    });
    let browser;
    try {
      server.listen(0, "127.0.0.1");
      await once(server, "listening");
      browser = await engine.launch({ timeout: 10000, ...(engine === chromium ? { channel: "chrome" } : {}) });
      const page = await browser.newPage();
      await page.goto(`http://127.0.0.1:${server.address().port}/`);
      const result = await page.evaluate(async files => {
        const { fillReleaseV1 } = await import(location.origin + "/fill.js");
        const cache = await caches.open("representations");
        for (const file of files) await fillReleaseV1({ files: [file] }, { base: location.href, store: cache });
        const keys = await cache.keys();
        const response = await cache.match(keys[0]);
        return { keys: keys.map(key => new URL(key.url).pathname), decoded: await response.text() };
      }, representations);
      assert.deepEqual(result, { keys: [`/__semio/${digest}/${original.length}`], decoded: fixture.body });
      assert.deepEqual(requests, [representations[0].path]);
    } finally {
      try { await browser?.close(); } finally { server.close(); }
    }
  });
}
