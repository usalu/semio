import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { test } from "node:test";
import { createEvidenceReader } from "../🟦️.ts";

const cases = JSON.parse(readFileSync(new URL("./🧫️cases.json", import.meta.url), "utf8"));

for (const fixture of cases) {
  test(fixture.name, async () => {
    const target = "g1-m01";
    const now = 3_000_000;
    const at = now - (fixture.age ?? 121_000);
    const address = fixture.publicAddress ? "192.0.2.1" : "10.0.0.1";
    const identity = { version: 1, origin: target, originId: target };
    const documents: Record<string, unknown> = {
      "activity.json": { ...identity, wallMs: at, stage: fixture.stage ?? "pause" },
      "attest.json": { ...identity, wallMs: at },
      "pool.json": { ...identity, updatedMs: at - (fixture.poolLag ?? 0), running: fixture.running ?? 0, held: fixture.held ?? 0 },
      "addresses.json": {
        version: 1, origin: target, name: `semio-${target}`, hostLabel: null, generation: 1,
        advertise: { enabled: true, duplicates: [], namedAs: null },
        observedAtMs: now - (fixture.addressAge ?? 121_000), ttlMs: 300_000,
        addresses: [{ address, family: "IPv4", interface: "eth0", prefix: 24, scope: fixture.publicAddress ? "global" : "private" }],
      },
    };
    if (fixture.retired !== undefined) documents["retired.json"] = { ...identity, retired: fixture.retired };
    if (fixture.ready) documents["ready.json"] = { ...identity, updatedMs: at, state: fixture.ready, ready: false };
    if (fixture.upgrade) documents["newer-code.json"] = { ...identity, atMs: at, state: fixture.upgrade };
    const ports: Parameters<typeof createEvidenceReader>[0] = {
      async read(path) {
        const name = basename(path);
        if (fixture.invalid === name) throw new Error("malformed evidence");
        if (!(name in documents)) throw Object.assign(new Error("not found"), { code: "ENOENT" });
        return documents[name];
      },
      async marker(path) {
        assert.match(path, /v1[/\\]fleet[/\\]power[/\\]maintenance[/\\]g1-m01$/u);
        return fixture.marker ?? false;
      },
      metrics() {
        const ids = new Set(["build.tasks.running", "build.tasks.queued", fixture.busy]);
        ids.delete(undefined);
        ids.delete(fixture.omit);
        return Object.fromEntries([...ids].map(id => {
          const busy = id === fixture.busy ? 1 : 0;
          return [id, [[at - 1_000, 1_000, 0, 2, 0, busy, busy, 0, 0]]];
        }));
      },
      async probe(host, port) {
        assert.equal(host, "10.0.0.1");
        assert.ok(port === 22977 || port === 22);
        return (port === 22 ? fixture.ssh : fixture.mesh) ?? "absent";
      },
    };
    const cancellation = new AbortController();
    if (fixture.cancelled) cancellation.abort();
    assert.deepEqual(await createEvidenceReader(ports)("/store", target, now, cancellation.signal), {
      offline: fixture.offline ?? false, idle: fixture.idle ?? false, maintenance: fixture.maintenance ?? false,
      healthy: fixture.healthy ?? false, at: fixture.unknownTime ? 0 : at,
    });
  });
}
