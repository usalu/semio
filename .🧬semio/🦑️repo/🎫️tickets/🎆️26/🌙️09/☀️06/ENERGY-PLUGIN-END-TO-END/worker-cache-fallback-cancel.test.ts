import { beforeAll, expect, test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import fixture from "./worker-cache-fallback-cancel.fixture.json" with { type: "json" };

type EventHandler = (event: any) => void;
let code: string;

beforeAll(async () => {
  const bundling = await Bun.build({
    entrypoints: [resolve("🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/storage-worker.ts")], target: "browser", format: "iife",
  });
  if (!bundling.success) throw new Error(bundling.logs.join("\n"));
  code = await bundling.outputs[0]!.text();

});

function harness(network: (request: Request, init?: RequestInit) => Promise<Response>) {
  const handlers = new Map<string, EventHandler>();
  const settled: Promise<unknown>[] = [];
  const worker = {
    location: new URL(fixture.origin),
    addEventListener(type: string, handler: EventHandler) { handlers.set(type, handler); },
  };
  const evaluate = new Function("globalThis", "SEMIO_RELEASE", "caches", "fetch", code);
  const manifest = {trees: ["/build-a/"], large: {}};
  evaluate(worker, manifest, {open: async () => { throw new Error("CacheStorage denied"); }}, network);
  const request = new Request(fixture.origin + fixture.path, {headers: {"x-semio-startup": fixture.download}});
  let delivery: Promise<Response> | undefined;
  handlers.get("fetch")!({
    request, clientId: fixture.client,
    respondWith(value: Promise<Response>) { delivery = value; },
    waitUntil(value: Promise<unknown>) { settled.push(value); },
  });
  if (!delivery) throw new Error("release asset was not handled");
  const cancel = (client = fixture.client, downloadId = fixture.download) => handlers.get("message")!({
    source: {id: client}, data: {type: "semio.startup-cancel", downloadId}, ports: [],
  });
  return { delivery, cancel, settled };
}

test("CacheStorage fallback keeps cancellation through headers and streaming", async () => {
  const schema = {
    type: "object", required: ["origin", "path", "client", "download", "streamHead", "body", "rows"],
    properties: {
      origin: {type: "string"}, path: {type: "string"}, client: {type: "string"}, download: {type: "string"},
      streamHead: {type: "string"}, body: {type: "string"},
      rows: {const: ["before headers", "after headers", "completed"]},
    },
  };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const started = Promise.withResolvers<RequestInit | undefined>();
  const before = harness((_request, init) => {
    started.resolve(init);
    return new Promise((_resolve, reject) => {
      init?.signal?.addEventListener("abort", () => reject(init.signal!.reason), {once: true});
    });
  });
  const init = await Promise.race([started.promise, before.delivery.then(() => { throw new Error("Fetched before the network started"); })]);
  expect(init?.signal).toBeDefined();
  expect(new Headers(init!.headers).get("x-semio-startup")).toBeNull();
  const rejected = before.delivery.then(() => undefined, error => error);
  before.cancel("another-tab");
  before.cancel(fixture.client, "old-download");
  expect(init!.signal!.aborted).toBe(false);
  before.cancel();
  expect(await rejected).toHaveProperty("name", "AbortError");
  expect(init!.signal!.aborted).toBe(true);

  let bodySignal: AbortSignal | undefined;
  const cancelledBody = Promise.withResolvers<unknown>();
  const encoder = new TextEncoder();
  const streaming = harness(async (_request, next) => {
    bodySignal = next?.signal ?? undefined;
    const body = new ReadableStream<Uint8Array>({
      start(controller) { controller.enqueue(encoder.encode(fixture.streamHead)); },
      cancel(reason) { cancelledBody.resolve(reason); },
    });
    return new Response(body, {headers: {"content-type": "application/wasm"}});
  });
  const response = await streaming.delivery;
  expect(response.headers.get("content-type")).toBe("application/wasm");
  const reader = response.body!.getReader();
  const entry = await reader.read();
  expect(new TextDecoder().decode(entry.value)).toBe(fixture.streamHead);
  const remainder = reader.read().then(() => undefined, error => error);
  streaming.cancel();
  expect(await remainder).toHaveProperty("name", "AbortError");
  expect(bodySignal?.aborted).toBe(true);
  expect(await cancelledBody.promise).toHaveProperty("name", "AbortError");
  await Promise.all(streaming.settled);

  let completedSignal: AbortSignal | undefined;
  const finished = harness(async (_request, next) => {
    completedSignal = next?.signal ?? undefined;
    return new Response(fixture.body, {status: 201, statusText: "Created"});
  });
  const complete = await finished.delivery;
  expect(complete.status).toBe(201);
  expect(complete.statusText).toBe("Created");
  expect(await complete.text()).toBe(fixture.body);
  await Promise.all(finished.settled);
  finished.cancel();
  expect(completedSignal?.aborted).toBe(false);
}, 5000);
