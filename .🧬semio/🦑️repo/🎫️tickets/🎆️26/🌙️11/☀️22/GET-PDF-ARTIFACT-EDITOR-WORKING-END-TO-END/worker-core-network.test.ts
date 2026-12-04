import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import { Database } from "bun:sqlite";
import retries from "./worker-core-retries.json";
import { observeCoreNetwork, SMALL_CORE_LIMIT } from "./worker-core-network.ts";
import { verifiedCoreReceipts } from "./browser-fingerprint.ts";
import vectors from "./worker-core-network.json";

const origin = "http://127.0.0.1:6260";
const name = "semio_hub_stdio_pdf_1_7_editors_component.core2.wasm";

test("small and streamed core receipts match neutral delivery vectors", async () => {
  expect(SMALL_CORE_LIMIT).toBe(65536);
  for (const vector of vectors) {
    const bytes = Buffer.alloc(vector.size, vector.fill);
    const hash = Buffer.from(await crypto.subtle.digest("SHA-256", bytes)).toString("hex");
    const events = new EventEmitter();
    const calls: string[] = [];
    const received = new Map();
    const pending = new Set<Promise<void>>();
    const stats = { bufferedBytes: 0, streamedBytes: 0, smallBytes: 0 };
    let redirected = false;
    const lane = { on: (method: string, handler: (event: any) => void) => events.on(method, handler), async send(method: string) { calls.push(method); if (method === "Network.getResponseBody") return { body: vector.body === "staged" ? bytes.toString("base64") : vector.body, base64Encoded: vector.base64Encoded }; if (method === "Network.streamResourceContent") return { bufferedData: bytes.toString("base64") }; return {}; } };
    await observeCoreNetwork(lane, origin, new Map([[name, bytes.length]]), received, pending, stats, () => { redirected = true; });
    events.emit("Network.requestWillBeSent", { requestId: "1", request: { url: (vector.foreign ? "http://localhost:6260" : origin) + "/" + name } });
    events.emit("Network.responseReceived", { requestId: "1", response: { url: origin + "/" + name, status: vector.status ?? 200 } });
    if (vector.redirect) events.emit("Network.requestWillBeSent", { requestId: "1", request: { url: origin + "/other" }, redirectResponse: {} });
    expect(calls, vector.name).toEqual(vector.branch === "stream" ? ["Network.enable", "Network.streamResourceContent"] : ["Network.enable"]);
    events.emit("Network.loadingFinished", { requestId: "1" });
    await Promise.all([...pending]);
    expect(calls, vector.name).toEqual(vector.branch === "small" ? ["Network.enable", "Network.getResponseBody"] : vector.branch === "stream" ? ["Network.enable", "Network.streamResourceContent"] : ["Network.enable"]);
    expect(stats.bufferedBytes, vector.name).toBe(vector.branch === "stream" ? bytes.length : 0);
    expect(stats.smallBytes, vector.name).toBe(vector.smallBytes);
    expect(!redirected && verifiedCoreReceipts({ [name]: hash }, [name], Object.fromEntries(received)), vector.name).toBe(vector.accepted);
  }
});


test("successful retry cannot hide an unverified HTTP 200", async () => {
  const db = new Database(":memory:");
  const oracle = db.query(`SELECT EXISTS (SELECT 1 FROM json_each(?1) WHERE json_extract(value, '$.status') = 200)
    AND NOT EXISTS (SELECT 1 FROM json_each(?1) WHERE (json_extract(value, '$.status') = 200 OR json_extract(value, '$.browserStatus') = 200)
      AND (json_extract(value, '$.status') IS NOT 200 OR json_extract(value, '$.browserStatus') IS NOT 200 OR json_type(value, '$.fulfilled') IS NOT 'true' OR COALESCE(json_extract(value, '$.error'), '') <> '' OR json_extract(value, '$.hash') IS NOT ?2)) AS accepted`);
  for (const vector of retries) {
    const bytes = Buffer.from("core");
    const hash = Buffer.from(await crypto.subtle.digest("SHA-256", bytes)).toString("hex");
    const events = new EventEmitter();
    const received = new Map();
    const pending = new Set<Promise<void>>();
    const lane = { on: (method: string, handler: (event: any) => void) => events.on(method, handler), async send(method: string) { return method === "Network.getResponseBody" ? { body: bytes.toString("base64"), base64Encoded: true } : {}; } };
    await observeCoreNetwork(lane, origin, new Map([[name, bytes.length]]), received, pending, { bufferedBytes: 0, streamedBytes: 0, smallBytes: 0 }, () => {});
    for (const [index, response] of [vector.first, { status: 200 }].entries()) {
      const requestId = String(index);
      events.emit("Network.requestWillBeSent", { requestId, request: { url: origin + "/" + name } });
      events.emit("Network.responseReceived", { requestId, response: { ...response, url: ("foreign" in response && response.foreign ? "http://localhost:6260" : origin) + "/" + name } });
      events.emit("Network.loadingFinished", { requestId });
      await Promise.all([...pending]);
    }
    const receipts = received.get(name);
    const independent = oracle.get(JSON.stringify(receipts), hash) as { accepted: number };
    expect(Boolean(independent.accepted), vector.name).toBe(vector.accepted);
    expect(verifiedCoreReceipts({ [name]: hash }, [name], Object.fromEntries(received)), vector.name).toBe(vector.accepted);
  }
  db.close();
});
