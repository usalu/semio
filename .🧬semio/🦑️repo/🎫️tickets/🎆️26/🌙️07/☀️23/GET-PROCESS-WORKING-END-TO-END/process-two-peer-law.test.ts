/** 🧪️ Exercises the concurrent journey's tree acceptance independently of a browser. */
import { strict as assert } from "node:assert";
import { test } from "node:test";
import { branchConvergenceV1, reconnectInputV1, splitBaselineV1, type Edge, type Step } from "./process-two-peer-law.ts";

const before: Step[] = [{ index: 0, id: "step-seed", kind: "Cut" }];
const pieces = ["step-seed#0", "step-seed#1"];
const baseline: Edge[] = [{ id: "stock", parent: null }, { id: "step-seed", parent: "stock" }, ...pieces.map(id => ({ id, parent: "step-seed" }))];
const final: Step[] = [...before, { index: 1, id: "step-a", kind: "Cut" }, { index: 2, id: "step-b", kind: "Cut" }];
const tree: Edge[] = [...baseline, { id: "step-a", parent: pieces[0]! }, { id: "step-b", parent: pieces[1]! }];
const projection = { a: final, b: final, treeA: tree, treeB: tree };

test("the baseline requires both shared outputs", () => {
  assert.equal(splitBaselineV1({ a: before, b: before, treeA: baseline, treeB: baseline }), true);
  assert.equal(splitBaselineV1({ a: before, b: before, treeA: baseline.slice(0, -1), treeB: baseline.slice(0, -1) }), false);
  assert.equal(splitBaselineV1({ a: before, b: before, treeA: baseline, treeB: baseline.slice(0, -1) }), false);
});
test("both new steps must survive on distinct outputs at both peers", () => {
  assert.equal(branchConvergenceV1(before, pieces, projection), true);
  assert.equal(branchConvergenceV1(before, pieces, { ...projection, b: final.slice(0, -1) }), false);
  assert.equal(branchConvergenceV1(before, [pieces[0]!, pieces[0]!], projection), false);
  assert.equal(branchConvergenceV1(before, pieces, { ...projection, treeB: [...baseline, { id: "step-a", parent: pieces[0]! }, { id: "step-b", parent: pieces[0]! }] }), false);
  assert.equal(branchConvergenceV1(before, pieces, { ...projection, treeB: [...tree, tree.at(-1)!] }), false);
});


test("reconnect resumes only from a shared real split output", () => {
  assert.equal(reconnectInputV1({ a: before, b: before, treeA: baseline, treeB: baseline }), pieces[0]);
  assert.equal(reconnectInputV1({ a: before, b: [], treeA: baseline, treeB: baseline }), null);
  assert.equal(reconnectInputV1({ a: before, b: before, treeA: baseline.slice(0, -1), treeB: baseline.slice(0, -1) }), null);
});

test("edit checkpoints retain the baseline and each actor's exact step", async () => {
  const { editCheckpointsV1 } = await import("./process-two-peer-law.ts");
  const steps = (...ids: string[]): Step[] => ids.map((id, index) => ({ index, id, kind: "Cut" }));
  const stages = [steps("step-seed"), steps("step-seed", "step-a"), steps("step-seed", "step-a", "step-b"), steps("step-seed", "step-b"), steps("step-seed"), steps("step-seed", "step-b"), steps("step-seed", "step-b")];
  assert.equal(editCheckpointsV1(stages), true);
  for (const [index, replacement] of [[3, steps("step-seed", "step-a")], [4, []], [5, steps("step-seed", "step-a")], [6, steps("step-seed")]] as const) {
    const invalid = stages.slice(); invalid[index] = replacement;
    assert.equal(editCheckpointsV1(invalid), false);
  }
});

test("cross-undo shared vectors match an independent SQLite parent and identity oracle", async () => {
  const { crossUndoStateV1 } = await import("./process-two-peer-law.ts");
  const { Database } = await import("bun:sqlite");
  const cases = (await import("./process-cross-undo-law.json")).default.cases;
  for (const row of cases) {
    const db = new Database(":memory:");
    let oracle: boolean;
    try {
      db.run("CREATE TABLE steps (id TEXT PRIMARY KEY, parent TEXT)");
      for (const id of row.ids) db.run("INSERT INTO steps VALUES (?, ?)", [id, (row.parents as Record<string, string>)[id] ?? null]);
      const count = (db.query("SELECT count(*) AS n FROM steps").get() as { n: number }).n;
      oracle = count === row.present.length + 1 && !!db.query("SELECT 1 FROM steps WHERE id='step-seed'").get()
        && row.present.every(id => !!db.query("SELECT 1 FROM steps WHERE id=? AND parent=?").get(id, id === "step-a" ? "step-seed#0" : "step-seed#1"));
    } finally { db.close(); }
    const steps: Step[] = row.ids.map((id, index) => ({ index, id, kind: "Cut" }));
    const edges: Edge[] = [...baseline, ...Object.entries(row.parents).map(([id, parent]) => ({ id, parent: parent as string }))];
    assert.equal(oracle, row.accept, row.name);
    assert.equal(crossUndoStateV1("step-seed", "step-a", "step-b", row.present, { a: steps, b: steps, treeA: edges, treeB: edges }), oracle, row.name);
  }
});
