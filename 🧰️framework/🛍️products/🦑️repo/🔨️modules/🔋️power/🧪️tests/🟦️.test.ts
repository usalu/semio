import { tmpdir } from "node:os";
import { test } from "node:test";
import assert from "node:assert/strict";
import cases from "./🔣️.json" with { type: "json" };
import { quorum, inventory, claim } from "../🟦️.ts";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";

const observers = ["g1-server", "g1-m01", "g1-m02"];
const outlet = { host: "192.168.1.1", id: "shellypstripg4-000000000001", channel: 0, name: "worker" };
for (const row of cases)
  test(row.name, () => {
    const votes = observers
      .slice(0, row.votes)
      .map((observer, i) => ({
        observer,
        at: 100000 - (i === 1 ? (row.age ?? 0) : 0),
        incident: i === 1 && row.mismatch ? "b" : "a",
        allow: !(i === 2 && row.veto),
      }));
    assert.equal(quorum(observers, votes, "a", 100000), row.want);
    assert.equal(quorum(observers, [votes[0], votes[0]], "a", 100000), false);
  });
test("reject ambiguous identity", () => {
  assert.throws(() => inventory({ observers, outlets: [outlet, outlet] }));
  assert.throws(() => inventory({ observers, outlets: [outlet, { ...outlet, host: "192.168.1.2", channel: 1 }] }));
  assert.throws(() => inventory({ observers: [...observers, "../x"], outlets: [outlet] }));
});
test("exclusive durable attempt", async () => {
  const root = mkdtempSync(join(process.env.POWER_TEST_ROOT ?? tmpdir(), "power-"));
  try {
    const results = await Promise.all(Array.from({ length: 16 }, () => claim(root, "g1-m03", { at: 1 })));
    assert.equal(results.filter(Boolean).length, 1);
    assert.equal(await claim(root, "g1-m03", { at: 2 }), false);
  } finally {
    rmSync(root, { recursive: true });
  }
});
