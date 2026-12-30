import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./engine-pack-pins.json" with { type: "json" };
import { captureEnginePinsV1, installEnginePinsV1, requireEnginePinHitsV1 } from "./engine-pack-pins";

test("exact routes serve captured bytes at both valid origins", async () => {
  const db = new Database(":memory:");
  try {
    for (const base of fixture.origins) {
      const bytes = [Buffer.from(fixture.fixture), Buffer.from(fixture.graph), Buffer.from(fixture.wasmHex, "hex")];
      let calls = 0;
      const read: typeof fetch = async (_url, init) => { expect(init?.redirect).toBe("error"); return new Response(bytes[calls++]!); };
      const pins = await captureEnginePinsV1(new URL(base), fixture.helper, read);
      expect(calls).toBe(3);
      const routes: { matcher: RegExp; handler: Function }[] = [];
      await installEnginePinsV1({ route: async (url, handler) => { routes.push({ matcher: url, handler }); } }, pins);
      expect(routes.map((route, i) => route.matcher.test(pins[i]!.url))).toEqual([true, true, true, true]);
      expect(routes.every((route, i) => !route.matcher.test(pins[i]!.url + "?other=1"))).toBe(true);
      expect(() => requireEnginePinHitsV1(pins)).toThrow();
      const expected = [...bytes, Buffer.from(fixture.helper)];
      for (const [i, pin] of pins.entries()) {
        await routes[i]!.handler({ fulfill: async ({ status, body, contentType }: { status: number; body: Buffer; contentType: string }) => {
          expect(status).toBe(200); expect(contentType).toBe(pin.type);
          expect(db.query("SELECT hex(?1)=hex(?2) AS same").get(body, expected[i])).toEqual({ same: 1 });
        } });
      }
      requireEnginePinHitsV1(pins);
      pins[0]!.bytes[0] ^= 1;
      await expect(routes[0]!.handler({ fulfill: async () => {} })).rejects.toThrow("changed");
    }
    await expect(captureEnginePinsV1(new URL(fixture.origins[0]!), fixture.helper, async () => new Response("no", { status: 404 }))).rejects.toThrow("refused");
  } finally { db.close(); }
});

test("the JSON scale route pins only its actual input representations", async () => {
  const origin = new URL(fixture.origins[1]!);
  const bytes = [Buffer.from(fixture.fixture), Buffer.from(fixture.graph), Buffer.from(fixture.wasmHex, "hex")];
  const pins = await captureEnginePinsV1(origin, undefined, async (url) => new Response(bytes[fixture.jsonAssets.indexOf(String(url).slice(origin.href.length))]!));
  expect(pins.map(pin => pin.url)).toEqual(fixture.jsonAssets.map(path => new URL(path, origin).href));
  const db = new Database(":memory:");
  try {
    await installEnginePinsV1({
      route: async (matcher, handle) => {
        const index = fixture.jsonAssets.findIndex(path => matcher.test(new URL(path, origin).href));
        expect(index).toBeGreaterThanOrEqual(0);
        await handle({ fulfill: async ({ body }) => { expect(db.query("SELECT hex(?1)=hex(?2) AS same").get(body, bytes[index])).toEqual({ same: 1 }); } });
      },
    }, pins);
    requireEnginePinHitsV1(pins);
  } finally { db.close(); }
});
