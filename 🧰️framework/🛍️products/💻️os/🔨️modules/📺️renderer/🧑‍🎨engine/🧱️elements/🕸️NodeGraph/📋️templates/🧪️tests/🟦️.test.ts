/** 🧪️ Template layout and palette rows against shared cases, the column of each node checked by d3-array's maximum over its sources. */

import { max } from "d3-array";
import { describe, expect, it } from "vitest";
import clusters from "../../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📋️templates/🧫️cases.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { templateFragment, templateOperation, templateSection } from "../🟦️.ts";

describe("flow templates", () => {
  it("lays the tree out as a fragment, one column right of the furthest source", () => {
    const fragment = JSON.parse(templateFragment(JSON.stringify(fixture.tree))!);
    expect(Object.fromEntries(fragment.nodes.map((node: { id: string; position: { x: number; y: number } }) => [node.id, [node.position.x, node.position.y]]))).toEqual(fixture.positions);
    const depth = (id: string): number => max(fixture.tree.synapses.filter((wire) => wire.to === id), (wire) => depth(wire.from) + 1) ?? 0;
    for (const node of fragment.nodes) expect(node.position.x).toBe(depth(node.id) * 220);
    expect(fragment.schema).toBe("s.flow.clipboard");
    expect(fragment.nodes[0].params).toContainEqual({ key: "params", value: "{\"count\":5}" });
    expect(fragment.edges[0]).toEqual({ id: "s1", from: { node: "series", port: "series" }, to: { node: "shuffle", port: "list" }, kind: "data" });
  });

  it("lays a cluster of a template down as a cluster node holding its own tree, as the guest does", () => {
    const fragment = JSON.parse(templateFragment(JSON.stringify(clusters.tree))!);
    expect(fragment.nodes.map((node: { id: string; kind: string; label: string; position: { x: number; y: number }; params: { key: string }[] }) => ({ id: node.id, kind: node.kind, label: node.label, x: node.position.x, y: node.position.y, params: node.params.map((param) => param.key) }))).toEqual(clusters.nodes);
    expect(JSON.parse(fragment.nodes[1].params[1].value)).toEqual(clusters.tree.neurons[1]!.tree);
  });

  it("offers each named template in the language of the interface and inserts it as one paste row", () => {
    const section = templateSection(fixture.catalogue, "de", "Vorlagen")!;
    expect(section.items!.map((item) => [item.action, item.name, item.summary])).toEqual([["list.template.order", "Ordnen", "Sortiert eine Reihe"]]);
    expect(templateOperation(fixture.catalogue, "list.template.order", { x: 3, y: 4 })).toMatchObject({ operation: "paste", x: 3, y: 4 });
    expect(templateOperation(fixture.catalogue, "missing", { x: 0, y: 0 })).toBeNull();
    expect(templateSection({}, "en", "Templates")).toBeNull();
  });
});
