/** 🧪️ Template layout and palette rows against shared cases, the column of each node checked by d3-array's maximum over its sources. */

import { max } from "d3-array";
import { describe, expect, it } from "vitest";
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
    expect(templateFragment("{\"neurons\":[{\"id\":\"c\",\"kind\":\"cluster\",\"tree\":{}}],\"synapses\":[]}")).toBeNull();
  });

  it("offers each named template in the language of the interface and inserts it as one paste row", () => {
    const section = templateSection(fixture.catalogue, "de", "Vorlagen")!;
    expect(section.items!.map((item) => [item.action, item.name, item.summary])).toEqual([["list.template.order", "Ordnen", "Sortiert eine Reihe"]]);
    expect(templateOperation(fixture.catalogue, "list.template.order", { x: 3, y: 4 })).toMatchObject({ operation: "paste", x: 3, y: 4 });
    expect(templateOperation(fixture.catalogue, "missing", { x: 0, y: 0 })).toBeNull();
    expect(templateSection({}, "en", "Templates")).toBeNull();
  });
});
