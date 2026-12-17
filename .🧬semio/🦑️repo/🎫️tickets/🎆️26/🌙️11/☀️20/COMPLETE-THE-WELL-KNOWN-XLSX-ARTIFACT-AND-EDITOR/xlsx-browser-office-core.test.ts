import {expect, test} from "bun:test";
import {join} from "node:path";
import {verifyOfficeCore} from "./xlsx-browser-office-core.ts";

test("the observed HTTP core is bound to the exact activation bytes", async () => {
  const local = join(import.meta.dir, "activation-digest-fixture.json");
  const server = Bun.serve({hostname: "127.0.0.1", port: 0, fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/core.wasm") return new Response(Bun.file(local));
    if (path === "/stale.wasm") return new Response("stale");
    return new Response(null, {status: 404});
  }});
  try {
    expect(await verifyOfficeCore(undefined, undefined)).toBeUndefined();
    await expect(verifyOfficeCore(local, undefined)).rejects.toThrow("did not load");
    expect(await verifyOfficeCore(local, new URL("/core.wasm", server.url))).toBe("a8b9de965e335b086854a906555bdc1b2774099be03ed5b7175e5c99474c0e90");
    await expect(verifyOfficeCore(local, new URL("/stale.wasm", server.url))).rejects.toThrow("managed instance");
    await expect(verifyOfficeCore(local, new URL("/missing.wasm", server.url))).rejects.toThrow("404");
  } finally {
    await server.stop(true);
  }
});
