import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import fixture from "./startup-transfer-order.json" with { type: "json" };

test("startup prioritizes the largest transfers without increasing lane count", async () => {
  const bodies = new Map(fixture.files.map(([name, count]) => [String(name), new Uint8Array(Number(count))]));
  const files = [...bodies].map(([path, body]) => ({
    path, bytes: body.byteLength, sha256: createHash("sha256").update(body).digest("hex"),
  }));
  let entered!: () => void, unblock!: () => void, active = 0, peak = 0, writes = 0;
  const full = new Promise<void>(resolve => { entered = resolve; });
  const held = new Promise<void>(resolve => { unblock = resolve; });
  const requests: string[] = [];
  const task = fillReleaseV1({ files }, {
    base: new URL("https://draw.example/"),
    store: { match: async () => undefined, put: async () => { writes++; } },
    lanes: fixture.lanes, largestFirst: true,
    fetchFile: async (url: string) => {
      active++;
      peak = Math.max(peak, active);
      const path = new URL(url).pathname.slice(1);
      requests.push(path);
      if (requests.length === fixture.lanes) entered();
      await held;
      active--;
      return new Response(bodies.get(path));
    },
  });
  try {
    await full;
    assert.deepEqual(requests, fixture.first);
    assert.equal(active, fixture.lanes);
  } finally { unblock(); await task; }
  assert.equal(peak, fixture.lanes);
  assert.equal(writes, files.length);
});
