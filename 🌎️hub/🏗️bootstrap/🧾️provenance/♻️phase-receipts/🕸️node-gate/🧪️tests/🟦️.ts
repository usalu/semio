import { test } from "bun:test";
import assert from "node:assert/strict";
import { canonicalPhaseJsonV1, type PhaseStoreV1 } from "../../🟦️.ts";
import { nodeGateV1, orderPhaseNodesV1, phaseNodesFromJobsV1, sha256HexV1, withNodeGateV1, type NodeGateV1, type PhaseNodeV1 } from "../🟦️.ts";

const bytes = (text: string) => new TextEncoder().encode(text);

function world() {
  const receipts = new Map<string, string>(), outputs = new Map<string, Uint8Array>(), disk = new Map<string, Map<string, string>>();
  let held = false;
  const store: PhaseStoreV1 = {
    readReceipt: async phase => receipts.get(phase) ?? null,
    writeReceipt: async (phase, text, output) => { outputs.set(phase, output); receipts.set(phase, text); },
    readOutput: async phase => outputs.get(phase) ?? null,
    withLease: async work => { assert.equal(held, false, "one lease holder"); held = true; try { return await work(); } finally { held = false; } },
  };
  const measure = async (id: string) => {
    const files = disk.get(id);
    if (!files || files.size === 0) return null;
    return bytes(canonicalPhaseJsonV1([...files].sort(([a], [b]) => (a < b ? -1 : 1)).map(([path, text]) => ({ path, sha256: sha256HexV1(text), bytes: text.length }))));
  };
  return { store, receipts, outputs, disk, measure };
}

const ENGINES = ["flow-wasm", "surface-wasm", "editor-wasm", "graph-wasm", "puzzle-wasm"];
const JOBS = [
  { id: "describe-tool", after: [] as string[] },
  ...ENGINES.map(id => ({ id, after: [] as string[] })),
  { id: "map-tiles", after: [] as string[] },
  { id: "bundle", after: [...ENGINES, "map-tiles"].map(id => `job:${id}`) },
  { id: "packed-fonts", after: ["job:bundle", "stage:browser"] },
];
const nodes = (inputs: Record<string, string> = {}, order = JOBS): PhaseNodeV1[] => phaseNodesFromJobsV1(order, id => ({ inputHashes: [sha256HexV1(`${id}:${inputs[id] ?? "v1"}`)], recipe: "release", lockfileSha256: sha256HexV1("lock"), toolchain: "rustc 1.99.0", target: "wasm32-unknown-unknown", features: ["b", "a"] }));

/** 🧪️ One driver pass in `after` order: a job runs only when the gate does not reuse it; its fake output carries the node inputs. */
async function drive(w: ReturnType<typeof world>, gate: NodeGateV1, declared: readonly PhaseNodeV1[], calls: string[], failAt?: string) {
  for (const node of orderPhaseNodesV1(declared)) {
    const decision = await gate.begin(node.id);
    if (decision.reused) continue;
    if (node.id === failAt) throw new Error(`job failed: ${node.id}`);
    calls.push(node.id);
    w.disk.set(node.id, new Map([[`${node.id}/pkg.wasm`, `${node.inputHashes[0]}:${[...node.after].join(",")}`]]));
    await decision.settle();
  }
}

export async function createNodeGateTests() {
  const w = world(), declared = nodes();
  const first: string[] = [];
  await assert.rejects(withNodeGateV1(w.store, "gen-1", declared, w.measure, gate => drive(w, gate, declared, first, "graph-wasm")), /job failed: graph-wasm/);
  assert.deepEqual(first, ["describe-tool", "flow-wasm", "surface-wasm", "editor-wasm"]);

  const second: string[] = [];
  const resumed = await withNodeGateV1(w.store, "gen-1", declared, w.measure, async gate => { await drive(w, gate, declared, second); return gate.report(); });
  assert.deepEqual(second, ["graph-wasm", "puzzle-wasm", "map-tiles", "bundle", "packed-fonts"]);
  assert.deepEqual(resumed.reused, ["describe-tool", "flow-wasm", "surface-wasm", "editor-wasm"]);
  assert.deepEqual(resumed.rejected, []);

  async function again(mutate: (x: ReturnType<typeof world>) => void, inputs: Record<string, string> = {}, generation = "gen-1") {
    mutate(w);
    const calls: string[] = [], report = await withNodeGateV1(w.store, generation, nodes(inputs), w.measure, async gate => { await drive(w, gate, nodes(inputs), calls); return gate.report(); });
    return { calls, report };
  }

  assert.deepEqual((await again(() => {})).calls, [], "settled retry rebuilds nothing");
  assert.deepEqual((await again(() => {}, { "surface-wasm": "v2" })).calls, ["surface-wasm", "bundle", "packed-fonts"], "one engine edit rebuilds the engine and its dependents only");
  assert.deepEqual((await again(() => {}, { "surface-wasm": "v2" })).calls, [], "and settles");

  const tampered = await again(x => x.disk.get("editor-wasm")!.set("editor-wasm/pkg.wasm", "tampered"), { "surface-wasm": "v2" });
  assert.deepEqual(tampered.report.rejected, [{ phase: "editor-wasm", reason: "output-witness-mismatch" }]);
  assert.deepEqual(tampered.calls, ["editor-wasm"], "an identical rebuild keeps the receipt id, so dependents stay valid");

  const missing = await again(x => x.disk.delete("flow-wasm"), { "surface-wasm": "v2" });
  assert.deepEqual(missing.report.rejected, [{ phase: "flow-wasm", reason: "missing-output" }]);
  assert.deepEqual(missing.calls, ["flow-wasm"]);

  const corrupt = await again(x => x.receipts.set("graph-wasm", "{not json"), { "surface-wasm": "v2" });
  assert.deepEqual(corrupt.report.rejected, [{ phase: "graph-wasm", reason: "corrupt-receipt" }]);
  assert.deepEqual(corrupt.calls, ["graph-wasm"]);

  const mixed = await again(() => {}, { "surface-wasm": "v2" }, "gen-2");
  assert.equal(mixed.report.rejected.length, JOBS.length);
  assert.ok(mixed.report.rejected.every(row => row.reason === "mixed-generation"));
  assert.equal(mixed.calls.length, JOBS.length, "a new generation rebuilds every node");

  const emptied = world(), solo = nodes();
  await assert.rejects(withNodeGateV1(emptied.store, "gen-1", solo, emptied.measure, async gate => { const decision = await gate.begin("describe-tool"); if (!decision.reused) await decision.settle(); }), /Job output members missing: describe-tool/);
  await assert.rejects(nodeGateV1(emptied.store, "gen-1", solo, emptied.measure).begin("bundle"), /prerequisite not settled/);
  await assert.rejects(nodeGateV1(emptied.store, "gen-1", solo, emptied.measure, { cancelled: () => true }).begin("describe-tool"), /cancelled/);
  assert.throws(() => orderPhaseNodesV1([{ ...solo[0]!, after: ["describe-tool"] }]), /Cyclic/);
}

if (import.meta.main) await createNodeGateTests();

test("node gate: resume after a late failure rebuilds only affected nodes, rejects bad outputs", async () => { await createNodeGateTests(); });
