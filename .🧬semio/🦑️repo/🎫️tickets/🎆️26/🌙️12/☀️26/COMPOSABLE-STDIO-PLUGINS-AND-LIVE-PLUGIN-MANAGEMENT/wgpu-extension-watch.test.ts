import { expect, test } from "bun:test";
import { DEV_STREAM_ROUTES, STREAM_MUX_PATH } from "@semio-tech/framework/backbone";
import { StreamMuxServerV1 } from "@semio-tech/framework/io/stream-mux";
import { createWgpuPageHostIo, watchWgpuExtensionStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";

test("the WGPU Store roster request requires a bounded HTTP fetch", async () => {
  const fetchBefore = globalThis.fetch;
  const signals: AbortSignal[] = [];
  const roster = { storeId: "a".repeat(32), revision: 1, extensions: [] };
  globalThis.fetch = (async (url, init) => {
    expect(String(url)).toEndWith("?roster=1");
    expect(init?.signal).toBeInstanceOf(AbortSignal);
    signals.push(init!.signal!);
    return Response.json(roster);
  }) as typeof fetch;
  try {
    const hostIo = createWgpuPageHostIo();
    const request = JSON.stringify({ op: "extension-store-list" });
    const abort = new AbortController();
    expect(JSON.parse(await hostIo(request, null))).toEqual(roster);
    expect(JSON.parse(await hostIo(request, null, abort.signal))).toEqual(roster);
    expect(signals[0]).not.toBe(signals[1]);
    abort.abort();
    expect(signals[1]?.aborted).toBe(true);
  } finally {
    globalThis.fetch = fetchBefore;
  }
});

test("the WGPU mount subscribes only to an announced Store and releases the subscription", async () => {
  const mux = new StreamMuxServerV1();
  const path = "/🧩️extension-modules/install";
  let enabled = false;
  let probes = 0;
  let unavailable = false;
  let attempts = 0;
  let changes = 0;
  let closed = 0;
  let disconnect = () => {};
  type Connection = ReturnType<typeof mux.connect>;
  mux.route(DEV_STREAM_ROUTES.extensionModules, { admit: key => key === "", snapshot: () => ({ kind: "snapshot", extensions: [] }) });
  const server = Bun.serve<{ connection?: Connection }>({ hostname: "127.0.0.1", port: 0, fetch(request) {
    const requestPath = decodeURIComponent(new URL(request.url).pathname);
    if (requestPath === path && request.method === "HEAD") {
      probes++;
      if (unavailable) {
        unavailable = false;
        return new Response(null, { status: 503 });
      }
      return new Response(null, { status: enabled ? 204 : 404 });
    }
    if (requestPath === STREAM_MUX_PATH && server.upgrade(request, { data: {}, headers: { "Sec-WebSocket-Protocol": "semio.stream-mux.v1" } })) {
      attempts++;
      return;
    }
    return new Response(null, { status: 404 });
  }, websocket: {
    open(socket) {
      disconnect = () => socket.close(1012, "fixture reconnect");
      socket.data.connection = mux.connect({ send: frame => { socket.send(frame); }, bufferedAmount: () => socket.getBufferedAmount(), close: (code, reason) => socket.close(code, reason) });
    },
    message(socket, message) { socket.data.connection?.receive(String(message)); },
    close(socket) { socket.data.connection?.closed(); closed++; },
  } });
  const originalFetch = globalThis.fetch;
  const formerLocation = Object.getOwnPropertyDescriptor(globalThis, "location");
  Object.defineProperty(globalThis, "location", { value: server.url, configurable: true });
  globalThis.fetch = ((input, init) => originalFetch(typeof input === "string" && input.startsWith("/") ? new URL(input, server.url) : input, init)) as typeof fetch;
  const mount = new AbortController();
  let stop = () => {};
  const awaitCount = async (count: number) => {
    for (let turn = 0; turn < 200 && changes < count; turn++) await Bun.sleep(10);
    expect(changes).toBe(count);
  };
  try {
    (await watchWgpuExtensionStore(() => changes++, mount.signal))();
    expect([attempts, probes]).toEqual([0, 1]);
    enabled = true;
    unavailable = true;
    stop = await watchWgpuExtensionStore(() => changes++, mount.signal);
    await awaitCount(1);
    expect(probes).toBe(3);
    mux.publish(DEV_STREAM_ROUTES.extensionModules, "", { kind: "snapshot", extensions: [{ extensionId: "fixture" }] });
    await awaitCount(2);
    disconnect();
    for (let turn = 0; turn < 100 && closed === 0; turn++) await Bun.sleep(5);
    expect(closed).toBe(1);
    mux.publish(DEV_STREAM_ROUTES.extensionModules, "", { kind: "snapshot", extensions: [] });
    await awaitCount(3);
    mount.abort();
    stop();
    mux.publish(DEV_STREAM_ROUTES.extensionModules, "", { kind: "snapshot", extensions: [] });
    await Bun.sleep(20);
    expect([changes, attempts]).toEqual([3, 2]);
  } finally {
    mount.abort();
    stop();
    mux.close();
    globalThis.fetch = originalFetch;
    if (formerLocation) Object.defineProperty(globalThis, "location", formerLocation);
    else Reflect.deleteProperty(globalThis, "location");
    server.stop(true);
  }
});
