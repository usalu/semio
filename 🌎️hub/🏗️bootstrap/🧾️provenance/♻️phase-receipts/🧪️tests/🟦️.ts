import { test } from "bun:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { canonicalPhaseJsonV1, phaseKeySha256V1, runResumablePhasesV1, sealPhaseReceiptV1, type PhaseDeclarationV1, type PhaseStoreV1 } from "../🟦️.ts";

const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const bytes = (text: string) => new TextEncoder().encode(text);

/** 🧪️ In-memory durable store: survives a simulated owner termination and refuses a second lease holder. */
function fakeStore() {
  const receipts = new Map<string, string>(), outputs = new Map<string, Uint8Array>();
  let held = false;
  const store: PhaseStoreV1 = {
    readReceipt: async phase => receipts.get(phase) ?? null,
    writeReceipt: async (phase, text, output) => { outputs.set(phase, output); receipts.set(phase, text); },
    readOutput: async phase => outputs.get(phase) ?? null,
    withLease: async work => { assert.equal(held, false, "one lease holder"); held = true; try { return await work(); } finally { held = false; } },
  };
  return { store, receipts, outputs };
}

const NAMES = ["hub", "component:stdio", "component:gis", "descriptor:gis", "actor:gis", "candidate", "publication-input"];
function plan(calls: string[], crashAt?: string): PhaseDeclarationV1[] {
  return NAMES.map((phase, index) => ({
    phase, needs: index === 0 ? [] : [NAMES[index - 1]!], inputHashes: [sha(`input-${index}`)], recipe: "release", lockfileSha256: sha("lock"), toolchain: "rustc 1.99.0", target: "wasm32-wasip2", features: ["b", "a"],
    run: async prerequisites => { if (phase === crashAt) throw new Error("owner terminated"); calls.push(phase); return bytes(`${phase}:${prerequisites.size}`); },
  }));
}

export async function createPhaseReceiptTests() {
  const fixture = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures", "🔣️.json"), "utf8"));
  for (const row of fixture) {
    assert.equal(phaseKeySha256V1(row.key), row.keySha256, row.name);
    assert.equal(canonicalPhaseJsonV1(sealPhaseReceiptV1(row.key, bytes(row.output))), canonicalPhaseJsonV1(row.receipt), row.name);
  }

  const world = fakeStore(), published: ReadonlyMap<string, string>[] = [];
  const publish = async (ids: ReadonlyMap<string, string>) => { published.push(ids); };
  const first: string[] = [];
  await assert.rejects(runResumablePhasesV1(world.store, "gen-1", plan(first, "descriptor:gis"), publish), /owner terminated/);
  assert.deepEqual(first, ["hub", "component:stdio", "component:gis"]);
  assert.equal(published.length, 0);

  const second: string[] = [];
  const resumed = await runResumablePhasesV1(world.store, "gen-1", plan(second), publish);
  assert.deepEqual(resumed.reused, ["hub", "component:stdio", "component:gis"]);
  assert.deepEqual(second, ["descriptor:gis", "actor:gis", "candidate", "publication-input"]);
  assert.equal(published.length, 1);

  const third: string[] = [];
  const settled = await runResumablePhasesV1(world.store, "gen-1", plan(third), publish);
  assert.deepEqual(third, []);
  assert.equal(settled.reused.length, NAMES.length);
  assert.equal(published.length, 2);

  async function damaged(mutate: (w: ReturnType<typeof fakeStore>) => void, generation = "gen-1") {
    const w = fakeStore();
    await runResumablePhasesV1(w.store, "gen-1", plan([]), async () => {});
    mutate(w);
    const calls: string[] = [];
    const run = await runResumablePhasesV1(w.store, generation, plan(calls), async () => {});
    return { calls, run };
  }
  const corrupt = await damaged(w => w.receipts.set("component:stdio", "{not json"));
  assert.deepEqual(corrupt.run.rejected, [{ phase: "component:stdio", reason: "corrupt-receipt" }]);
  assert.deepEqual(corrupt.calls, ["component:stdio"]);
  const missing = await damaged(w => w.receipts.delete("component:gis"));
  assert.deepEqual(missing.calls, ["component:gis"]);
  assert.deepEqual(missing.run.rejected, []);
  const tampered = await damaged(w => w.outputs.set("hub", bytes("other")));
  assert.deepEqual(tampered.run.rejected, [{ phase: "hub", reason: "output-witness-mismatch" }]);
  assert.deepEqual(tampered.calls, ["hub"]);
  const mixed = await damaged(() => {}, "gen-2");
  assert.deepEqual(mixed.run.rejected, NAMES.map(phase => ({ phase, reason: "mixed-generation" })));
  assert.deepEqual(mixed.calls, NAMES);
  const forged = await damaged(w => w.receipts.set("hub", w.receipts.get("hub")!.replace(/"byteLength":\d+/u, '"byteLength":1')));
  assert.deepEqual(forged.run.rejected, [{ phase: "hub", reason: "corrupt-receipt" }]);
  const staleKey = await damaged(w => { const body = JSON.parse(w.receipts.get("hub")!); body.key.recipe = "other"; w.receipts.set("hub", JSON.stringify(body)); });
  assert.deepEqual(staleKey.run.rejected, [{ phase: "hub", reason: "corrupt-receipt" }]);

  const cancelled = fakeStore();
  await assert.rejects(runResumablePhasesV1(cancelled.store, "gen-1", plan([]), async () => {}, { cancelled: () => true }), /cancelled/);
  console.log("phase-receipt-tests: ok");
}

if (import.meta.main) await createPhaseReceiptTests();

test("phase receipts: keys, seals, resume after owner termination", async () => { await createPhaseReceiptTests(); });
