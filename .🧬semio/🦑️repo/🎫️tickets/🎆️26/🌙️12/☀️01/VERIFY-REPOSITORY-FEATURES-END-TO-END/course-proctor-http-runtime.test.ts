import { expect, test } from "bun:test";
import { createServer } from "node:http";
import { resolve } from "node:path";

const { proctorTransport, ProctorUnavailable, ProctorThrottled } = await import(resolve("🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🛂️proctor/🟦️.ts"));

test("the actual course HTTP transport bounds a stalled body and respects a proctor retry", async () => {
  const server = createServer((request, response) => {
    if (request.url === "/stall") {
      response.writeHead(200, { "content-type": "application/json" });
      response.write("{");
    } else if (request.url === "/throttle") {
      response.writeHead(429, { "content-type": "application/json", "retry-after": "2" }).end(JSON.stringify({ allowance: "sign-up" }));
    } else response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify({ ok: true }));
  });
  await new Promise<void>(ready => server.listen(0, "127.0.0.1", ready));
  try {
    const address = server.address();
    if (!address || typeof address === "string") throw Error("Loopback address required");
    const transport = proctorTransport(`http://127.0.0.1:${address.port}`, 150)();
    const request = (path: string) => ({ method: "GET", path, headers: {}, query: {} });
    const success = await transport.send(request("/ok"));
    expect(await success.text()).toBe('{"ok":true}');
    try { await transport.send(request("/throttle")); throw Error("Expected throttling"); }
    catch (error) { expect(error).toBeInstanceOf(ProctorThrottled); expect((error as InstanceType<typeof ProctorThrottled>).retryAfterMs).toBe(2000); expect((error as InstanceType<typeof ProctorThrottled>).allowance).toBe("sign-up"); }
    const start = Date.now();
    await expect(transport.send(request("/stall"))).rejects.toBeInstanceOf(ProctorUnavailable);
    expect(Date.now() - start).toBeLessThan(2000);
    expect(await (await transport.send(request("/ok"))).text()).toBe('{"ok":true}');
    const abort = new AbortController(), reason = new Error("learner left");
    const cancelled = proctorTransport(`http://127.0.0.1:${address.port}`, 2000)(abort.signal).send(request("/stall"));
    setTimeout(() => abort.abort(reason), 20);
    await expect(cancelled).rejects.toBe(reason);
  } finally {
    await new Promise<void>(done => { server.close(() => done()); server.closeAllConnections(); });
  }
});
