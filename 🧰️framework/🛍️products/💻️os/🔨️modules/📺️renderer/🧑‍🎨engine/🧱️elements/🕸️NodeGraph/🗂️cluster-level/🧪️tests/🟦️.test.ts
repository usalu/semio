/** 🧪️ The scene inside a cluster against the shared case, its wiring checked against graphlib. */

import { Graph } from "graphlib";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { clusterLevel, levelFocus, levelInstances, levelSelection } from "../🟦️.ts";
import { provisionalNodes } from "../../✋️provisional/🟦️.tsx";

const scene = { nodes: [], edges: [], selection: ["note"], editable: true, evalJson: "{}", viewport: { x: 5, y: 5, zoom: 2 }, interactionDomain: { id: "graph", nodeTargetPrefix: "n", edgeTargetPrefix: "e", handleTargetPrefix: "h" }, hostSnapshotJson: JSON.stringify(fixture.hostSnapshot) };

describe("cluster level", () => {
  const level = clusterLevel(scene, fixture.level.path, fixture.operators)!;
  const inner = JSON.parse(level.scene.hostSnapshotJson!) as { widgets: { id: string; kind: string }[]; synapses: { from: string; fromPort: string; to: string; toPort: string }[]; layout: unknown };

  it("shows the cluster's operators and its inputs and outputs as named nodes", () => {
    expect(level.crumbs).toEqual(fixture.level.crumbs);
    expect(level.scene.nodes!.map((node) => [node.id, inner.widgets.find((widget) => widget.id === node.id)!.kind, node.label])).toEqual(fixture.level.widgets);
    expect(inner.synapses.map((wire) => [wire.from, wire.fromPort, wire.to, wire.toPort])).toEqual(fixture.level.wires);
    expect(inner.layout).toEqual(fixture.level.layout);
  });

  it("stays editable when the document is, names its level in the selection targets and keeps no stale values", () => {
    expect([level.scene.editable, level.scene.selection, level.scene.interactionDomain, level.scene.evalJson]).toEqual([true, [], { id: "graph", nodeTargetPrefix: "ncluster_1::", edgeTargetPrefix: "ecluster_1::", handleTargetPrefix: "hcluster_1::" }, undefined]);
  });

  it.each(fixture.selection)("selects $level at $path", ({ document, path, level: expected }) => {
    expect(levelSelection(document, path)).toEqual(expected);
    const oracle = new RegExp(`^${path.map((id) => `${id}::`).join("")}((?:(?!::).)+)$`);
    expect(document.flatMap((id) => oracle.exec(id)?.[1] ?? [])).toEqual(expected);
  });

  it.each(fixture.provisional)("marks the inner rows that rest on a held value: $nodes", ({ channels, path, nodes }) => {
    const held = { ...scene, evalJson: JSON.stringify(channels), capabilitiesJson: JSON.stringify({ evaluation: { provisional: ["cluster_1"] } }) };
    expect(provisionalNodes(clusterLevel(held, path, fixture.operators)!.scene.capabilitiesJson)).toEqual(nodes);
  });

  it("reads the instances of a page in item order", () => {
    const { path, channels, expected } = fixture.instances;
    expect(levelInstances({ ...scene, evalJson: JSON.stringify({ version: 1, channels }) }, path)).toEqual(expected);
    const oracle = Object.entries(channels).flatMap(([key, row]) => { const match = /^cluster_1\/#(\d+)\/([^/]+)$/.exec(key); return match ? [{ index: Number(match[1]), id: match[2]!, row }] : []; });
    expect(expected.flatMap((instance) => Object.entries(instance.rows).map(([id, row]) => ({ index: instance.index, id, row })))).toEqual(oracle.sort((left, right) => left.index - right.index));
  });

  it("frames the chosen nodes of a level and hides only its own previews", () => {
    const { nodes, ids, size, camera } = fixture.focus;
    const found = levelFocus(nodes.map((node) => ({ ...node, label: node.id, inputs: [], outputs: [] })), ids, size)!;
    expect(found).toEqual(camera);
    const graph = new Graph();
    for (const node of nodes) graph.setNode(node.id, node);
    const chosen = ids.map((id) => graph.node(id) as (typeof nodes)[number]);
    const span = (at: "x" | "y", extent: "width" | "height") => [Math.min(...chosen.map((node) => node[at] - node[extent] / 2)), Math.max(...chosen.map((node) => node[at] + node[extent] / 2))] as const;
    expect([(span("x", "width")[0] + span("x", "width")[1]) / 2, (span("y", "height")[0] + span("y", "height")[1]) / 2]).toEqual([camera.x, camera.y]);
    expect(levelFocus([], ids, size)).toBeNull();
    expect(clusterLevel({ ...scene, previewOffJson: JSON.stringify(["note", "cluster_1::sum"]) }, ["cluster_1"], fixture.operators)!.scene.previewOffJson).toBe('["sum"]');
  });

  it("wires every port its edges name, as one path from the inputs to the outputs", () => {
    const graph = new Graph({ directed: true });
    for (const edge of level.scene.edges!) {
      expect(level.scene.nodes!.find((node) => node.id === edge.sourceNodeId)!.outputs.map((port) => port.id)).toContain(edge.sourcePortId);
      expect(level.scene.nodes!.find((node) => node.id === edge.targetNodeId)!.inputs.map((port) => port.id)).toContain(edge.targetPortId);
      graph.setEdge(edge.sourceNodeId, edge.targetNodeId);
    }
    expect([graph.sources().sort(), graph.sinks()]).toEqual([["__in_1", "gain"], ["__out_2"]]);
  });

  it.each(fixture.missing)("has no level at %j", (...path) => expect(clusterLevel(scene, path, fixture.operators)).toBeNull());
});
