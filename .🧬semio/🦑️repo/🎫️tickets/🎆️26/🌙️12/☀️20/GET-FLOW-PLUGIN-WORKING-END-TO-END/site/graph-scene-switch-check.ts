import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "../engine-demo.json" with { type: "json" };
import scale from "../engine-scale.json" with { type: "json" };

const packageRoot = resolve(process.argv[2] ?? ".cache/b/p/m/browser/release/wasm-packages/0eac234ec2c308c96333b196");
const bindings = await import(resolve(packageRoot, "framework_os_node_graph.js"));
const wasm = await Bun.file(resolve(packageRoot, "framework_os_node_graph_bg.wasm")).arrayBuffer();
await bindings.default({ module_or_path: wasm });
const db = new Database(":memory:");
const overlaps = db.query(`
  SELECT EXISTS(
    SELECT value FROM json_each(?1) INTERSECT SELECT value FROM json_each(?2)
  ) AS present
`);
const previousViewport = { x: 100, y: 120, zoom: 1 };
const incomingViewport = { x: 200, y: 240, zoom: 0.75 };
const scene = (nodes: typeof fixture.scene.nodes, viewport: typeof previousViewport) =>
  JSON.stringify({ nodes, edges: [], viewport });
const samples: { size: number; overlaps: boolean; milliseconds: number[] }[] = [];

try {
  for (const size of scale.sizes) {
    const previous = Array.from({ length: size }, (_, i) => ({
      ...fixture.scene.nodes[1]!,
      id: `old-${i}`,
      x: (i % 50) * 150,
      y: Math.floor(i / 50) * 150,
    }));
    const previousIds = JSON.stringify(previous.map(node => node.id));
    const first = scene(previous, previousViewport);
    const changed = [
      previous.map(node => ({ ...node, x: node.x + 1 })),
      previous.map((node, i) => ({ ...node, id: `new-${i}` })),
    ];
    for (const incoming of changed) {
      const match = overlaps.get(previousIds, JSON.stringify(incoming.map(node => node.id))) as { present: number };
      const expectedViewport = match.present ? previousViewport : incomingViewport;
      const next = scene(incoming, incomingViewport);
      const milliseconds: number[] = [];
      for (let trial = 0; trial < scale.trials; trial++) {
        const graph = new bindings.GraphSession();
        try {
          graph.setSize(1280, 800, 1);
          graph.syncFromSceneJson(first);
          assert.deepEqual(graph.viewport(), previousViewport);
          const start = performance.now();
          graph.syncFromSceneJson(next);
          milliseconds.push(performance.now() - start);
          assert.deepEqual(graph.viewport(), expectedViewport);
        } finally {
          graph.free();
        }
      }
      samples.push({ size, overlaps: Boolean(match.present), milliseconds });
    }
  }
  console.log(JSON.stringify({ packageRoot, samples }));
} finally {
  db.close();
}
