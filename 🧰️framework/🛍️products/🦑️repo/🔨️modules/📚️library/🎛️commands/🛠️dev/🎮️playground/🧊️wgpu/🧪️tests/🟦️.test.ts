import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./🔣️.json";
import witnessCases from "./🧫️renderer-witness.json";
import { ensureWgpuBrowserPublicationsV1, ensureWgpuRendererPublicationV1, verifyWgpuCompilerStoreV1, verifyHeldWgpuRendererV1 } from "../🟦️.ts";

test("WGPU boot owners regenerate exactly the stale and missing bytes", async () => {
  using db = new Database(":memory:");
  for (const row of cases) {
    const generated: number[] = []; let preparations = 0;
    const entries = ["a", "b", "c"].map((content, index) => ({ render: async () => ({ path: String(index), content }), generate: async () => { generated.push(index); } }));
    await ensureWgpuBrowserPublicationsV1(entries, path => row.present[Number(path)] ?? undefined, async () => { preparations++; });
    const independent = row.present.flatMap((value, index) => (db.query("select ? is not ? as stale").get(value, ["a", "b", "c"][index]) as {stale: number}).stale ? [index] : []);
    expect(independent).toEqual(row.expected); expect(generated).toEqual(independent); expect(preparations).toBe(1);
  }
});

test("render failure is not mistaken for a stale publication", async () => {
  let prepared = false;
  await expect(ensureWgpuBrowserPublicationsV1([{ render: async () => { throw Error("authority denied"); }, generate: async () => {} }], () => undefined, async () => { prepared = true; })).rejects.toThrow("authority denied");
  expect(prepared).toBe(true);
});

test("preparing generated inputs rechecks every owner", async () => {
  const generated: number[] = []; let prepared = false;
  const entries = [0, 1].map(index => ({ render: async () => ({ path: String(index), content: prepared ? "new" : index ? "old" : "new" }), generate: async () => { generated.push(index); } }));
  await ensureWgpuBrowserPublicationsV1(entries, () => "old", async () => { prepared = true; });
  expect(generated).toEqual([0, 1]);
});

test("missing generated UI inputs are prepared before rendering any browser entry", async () => {
  let inputExists = false;
  await ensureWgpuBrowserPublicationsV1([{ render: async () => { if (!inputExists) throw Error("missing UI"); return { path: "boot", content: "current" }; }, generate: async () => {} }], () => "current", async () => { inputExists = true; });
  expect(inputExists).toBe(true);
});

test("renderer publication reuses only a current source witness", async () => {
  using db = new Database(":memory:");
  for (const row of witnessCases) {
    const oracle = db.query("select not ? as builds, ? as accepted, ? and not ? and not coalesce(?, 0) as recoveries")
      .get(Number(row.witnesses[0]), row.witnesses.at(-1) === undefined ? null : Number(row.witnesses.at(-1)), Number(row.recovery ?? false), Number(row.witnesses[0]), row.witnesses[1] === undefined ? null : Number(row.witnesses[1])) as { builds: number; accepted: number; recoveries: number };
    expect(Boolean(oracle.builds)).toBe(Boolean(row.builds)); expect(Boolean(oracle.accepted)).toBe(row.accepted);
    expect(oracle.recoveries).toBe(row.recoveries ?? 0);
    let builds = 0, checks = 0, recoveries = 0;
    const recover = row.recovery ? async () => { recoveries++; } : undefined;
    const run = ensureWgpuRendererPublicationV1(async () => row.witnesses[checks++] ?? false, async () => { builds++; }, recover);
    if (row.accepted) await expect(run).resolves.toBeUndefined(); else await expect(run).rejects.toThrow("current-renderer-wasm-witness-required-after-build");
    expect(builds).toBe(row.builds); expect(recoveries).toBe(oracle.recoveries); expect(checks).toBe(row.witnesses.length);
  }
});

test("renderer witness rechecks compiler storage around currentness verification", async () => {
  const order: string[] = [];
  const result = await verifyWgpuCompilerStoreV1({ recheck: async () => { order.push("recheck"); } }, async () => { order.push("verify"); return true; });
  expect(result).toBe(true); expect(order).toEqual(["recheck", "verify", "recheck"]);
});

test("renderer verification finishes before its compiler lane is released", async () => {
  const events: string[] = []; let held = true;
  const receipt = await verifyHeldWgpuRendererV1(async () => { events.push("publish"); return "receipt"; }, async value => { expect(held).toBe(true); expect(value).toBe("receipt"); events.push("verify"); });
  held = false; events.push("release");
  expect(receipt).toBe("receipt"); expect(events).toEqual(["publish", "verify", "release"]);
  await expect(verifyHeldWgpuRendererV1(async () => "receipt", async () => { throw Error("stale"); })).rejects.toThrow("stale");
});
