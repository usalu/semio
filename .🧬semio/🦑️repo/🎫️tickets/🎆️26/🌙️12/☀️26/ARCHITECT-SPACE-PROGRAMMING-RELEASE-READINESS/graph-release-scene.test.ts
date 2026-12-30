import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv";
import fixture from "./graph-release-scene.json" with { type: "json" };

test("published GraphSession synchronizes added and renamed nodes", async () => {
  const root = resolve(".cache/b/p/m/browser/release/wasm-packages/0eac234ec2c308c96333b196");
  const runtime = await import(root + "/framework_os_node_graph.js");
  runtime.initSync({ module: await readFile(root + "/framework_os_node_graph_bg.wasm") });
  const graph = new runtime.GraphSession();
  const packedGraph = new runtime.GraphSession();
  const { sceneToSyncPack } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🖼️dag-overlays/🟦️.tsx"));
  const validate = new Ajv().compile({ type: "object", required: ["schema", "camera", "nodes", "edges"], properties: { schema: { const: "dag.host_snapshot" }, camera: { type: "object", required: ["x", "y", "zoom"] }, nodes: { type: "array", items: { type: "object", required: ["id", "name"], properties: { id: { type: "string" }, name: { type: "string" } } } }, edges: { type: "array" } } });
  try {
    graph.setSize(fixture.width, fixture.height, fixture.dpr);
    packedGraph.setSize(fixture.width, fixture.height, fixture.dpr);
    for (const stage of fixture.stages) {
      graph.syncFromSceneJson(JSON.stringify(stage));
      packedGraph.syncFromScenePack(sceneToSyncPack(stage));
      expect(JSON.parse(packedGraph.hostSnapshotJson())).toEqual(JSON.parse(graph.hostSnapshotJson()));
      expect(JSON.parse(packedGraph.labelOverlayPaintStateJson())).toEqual(JSON.parse(graph.labelOverlayPaintStateJson()));
      const snapshot = JSON.parse(graph.hostSnapshotJson());
      expect(validate(snapshot)).toBe(true);
      expect(snapshot.nodes.map((node: { id: string; name: string }) => [node.id, node.name])).toEqual(stage.nodes.map(node => [node.id, node.label]));
      expect(snapshot.edges).toEqual([]);
      expect(snapshot.camera.x).toBe(5);
      const paint = JSON.parse(graph.labelOverlayPaintStateJson());
      expect([paint.width, paint.height]).toEqual([fixture.width, fixture.height]);
      expect(paint.labels.filter((label: { role: string }) => label.role === "title").map((label: { id: string; text: string }) => [label.id, label.text])).toEqual(stage.nodes.map(node => [node.id, node.label]));
    }
  } finally { graph.free(); packedGraph.free(); }
});
