import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const workerLocation = new URL("../".repeat(7) + "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🌐️static-offline/🟦️.mjs", import.meta.url);
const { staticOfflineWorkerV1 } = await import(workerLocation.href);
const { stalledOrigin, callerAbort } = JSON.parse(await readFile(new URL("./🧪️cases.json", workerLocation), "utf8"));
const source = staticOfflineWorkerV1([{ path: "/index.html", bytes: 0, sha256: "0".repeat(64) }], "stall-oracle");
const guard = setTimeout(() => { throw new Error("offline origin oracle timed out"); }, 10000);
guard.unref();

const cases = [...stalledOrigin.cases, ...callerAbort];
for (const row of cases) {
  const started = Promise.withResolvers();
  const closed = Promise.withResolvers();
  const lookedUp = Promise.withResolvers();
  let requests = 0;
  const server = createServer((_request, reply) => {
    requests++;
    reply.once("close", () => closed.resolve(reply.writableEnded));
    started.resolve(reply);
  });
  server.listen(0, "127.0.0.1");
  try {
    await once(server, "listening");
    const origin = "http://127.0.0.1:" + server.address().port;
    const handlers = new Map();
    let deadline;
    runInNewContext(source, {
      self: { location: { origin }, addEventListener: (name, handler) => handlers.set(name, handler) },
      caches: { open: async () => ({ match: async path => {
        assert.equal(path, "/index.html");
        lookedUp.resolve();
        return row.cached ? new Response("cache") : undefined;
      } }) },
      URL, Request, Response, AbortController, AbortSignal: row.nativeComposition ? AbortSignal : {}, fetch,
      setTimeout: (callback, delay) => { assert.equal(delay, stalledOrigin.graceMs); deadline = callback; },
      clearTimeout: () => {},
    });
    let outcome;
    const caller = new AbortController();
    const request = new Request(origin + "/", { signal: caller.signal });
    if (row.timing === "before-fetch") caller.abort();
    handlers.get("fetch")({ request, respondWith: pending => { outcome = pending; } });
    if (row.timing === "before-fetch") {
      assert.equal((await outcome).type, "error");
      assert.equal(requests, 0);
    } else {
      const reply = await started.promise;
      if (row.timing === "during-fetch") {
        caller.abort();
        assert.equal((await outcome).type, "error");
      } else {
        deadline();
        await lookedUp.promise;
        if (!row.cached) reply.end("network");
        assert.equal(await (await outcome).text(), row.source);
      }
      assert.equal(await closed.promise, row.cached === false);
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}
clearTimeout(guard);
console.log("Node Fetch origin socket and response matched " + cases.length + " cases");
