import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "./engine-demo.json" with { type: "json" };
import scale from "./engine-scale.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:55870/");
assert.equal(origin.hostname, "127.0.0.1");
const { chromium } = await import(resolve("node_modules/playwright/index.mjs"));
const browser = await chromium.launch({ channel: "chrome" });
const db = new Database(":memory:");
const { sizes, trials } = scale;
const baselineJson = process.argv.includes("--baseline-json");
try {
  const page = await browser.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  const opened = await page.goto(new URL("/fixture.json", origin).href);
  assert.ok(opened?.ok());
  const { samples, failures } = await page.evaluate(async ({ sizes, trials, node, viewport, baselineJson }) => {
    const moduleUrl = new URL("/graph/framework_os_node_graph.js", location.href).href;
    const graph = await import(moduleUrl);
    await graph.default();
    const results = [];
    const failures: { size: number; trial: number; phase: string; error: string; syncMs?: number; selectMs?: number }[] = [];
    for (const size of sizes) {
      const expectedIds = Array.from({ length: size }, (_, i) => `node-${i}`);
      const nodes = expectedIds.map((id, i) => ({ ...node, id, x: (i % 50) * 150, y: Math.floor(i / 50) * 150 }));
      const scene = JSON.stringify({ nodes, edges: [], viewport });
      let firstSelection: string[] | undefined;
      for (let trial = 0; trial < trials; trial++) {
        const session = new graph.GraphSession();
        let phase = "setSize";
        let syncMs: number | undefined;
        let selectMs: number | undefined;
        try {
          session.setSize(1280, 800, 1);
          const start = performance.now();
          phase = "syncFromSceneJson";
          session.syncFromSceneJson(scene);
          const synced = performance.now();
          syncMs = synced - start;
          phase = "selectAll";
          session.selectAll();
          const selectedAt = performance.now();
          selectMs = selectedAt - synced;
          phase = baselineJson ? "selectedNodeIdsJson" : "selectedNodeIds";
          const selected: string[] = baselineJson ? JSON.parse(session.selectedNodeIdsJson()) : session.selectedNodeIds();
          const readbackMs = performance.now() - selectedAt;
          if (!Array.isArray(selected)) throw new TypeError("Graph selection did not return an array");
          firstSelection ??= selected;
          const stableOrder = selected.length === firstSelection.length
            && selected.every((id, index) => id === firstSelection[index]);
          results.push({ size, trial, syncMs, selectMs, readbackMs, stableOrder,
            selectedCount: selected.length, selected: trial === 0 ? selected : [] });
        } catch (error) {
          failures.push({ size, trial, phase, error: String(error), syncMs, selectMs });
          break;
        } finally {
          session.free();
        }
      }
    }
    return { samples: results, failures };
  }, { sizes, trials, node: fixture.scene.nodes[1], viewport: fixture.scene.viewport, baselineJson });
  assert.deepEqual(errors, []);
  for (const size of sizes) {
    const { ids } = db.query(`WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i+1<?1)
      SELECT json_group_array(id) AS ids FROM (SELECT 'node-' || i AS id FROM n ORDER BY i)`).get(size) as { ids: string };
    const runs = samples.filter(sample => sample.size === size);
    if (!runs.length) continue;
    assert.deepEqual(runs[0].selected, JSON.parse(ids));
    assert.equal(runs.length, trials);
    assert.ok(runs.every(sample => sample.selectedCount === size && sample.stableOrder));
  }
  console.log(JSON.stringify({ chrome: browser.version(), samples: samples.map(({ selected, ...measurements }) => measurements), failures }));
  assert.deepEqual(failures, []);
  assert.equal(samples.length, sizes.length * trials);
} finally {
  db.close();
  await browser.close();
}
