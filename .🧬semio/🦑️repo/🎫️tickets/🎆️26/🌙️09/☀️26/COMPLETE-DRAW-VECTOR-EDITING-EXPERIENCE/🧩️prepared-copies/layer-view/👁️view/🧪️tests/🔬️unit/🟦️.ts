/** 👁️ The paint order the layer view fixture states, produced a second time by d3-hierarchy. */
import { describe, expect, test } from "bun:test";
import { hierarchy, stratify, type HierarchyNode } from "d3-hierarchy";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🌳️layer-view/🔣️.json";

type Layer = { id: string; kind: string; visible: boolean; locked: boolean; layers?: Layer[]; children?: Layer[] | string[] };
type Link = { id: string; parent: string | null };

const nested = (layer: Layer): Layer[] | undefined => layer.layers ?? (layer.kind === "group" ? (layer.children as Layer[]) : undefined);

function preorder<T>(root: HierarchyNode<T>): HierarchyNode<T>[] {
  const out: HierarchyNode<T>[] = [];
  root.eachBefore((node) => void out.push(node));
  return out.slice(1);
}

function links(layers: number, roots: number, fanout: number): Link[] {
  const parent = (at: number) => (at < roots ? "root" : `layer-${Math.floor((at - roots) / fanout)}`);
  return [{ id: "root", parent: null }, ...Array.from({ length: layers }, (_, at) => ({ id: `layer-${at}`, parent: parent(at) }))];
}

describe("drawing layer view order", () => {
  test("every kind in paint order", () => {
    const root = hierarchy<Layer>({ id: "root", kind: "root", visible: true, locked: false, layers: fixture.document.layers as Layer[] }, nested);
    const rows = preorder(root).map((node) => ({ id: node.data.id, kind: node.data.kind, depth: node.depth - 1, index: node.parent!.children!.indexOf(node), visible: node.data.visible, locked: node.data.locked, children: node.children?.length ?? 0 }));
    expect(rows).toEqual(fixture.rows);
  });

  for (const row of fixture.generated) {
    test(row.name, () => {
      const root = stratify<Link>().id((link) => link.id).parentId((link) => link.parent)(links(row.layers, row.roots, row.fanout));
      const nodes = preorder(root);
      const order = nodes.reduce((hash, node) => Math.imul(hash ^ Number(node.id!.slice("layer-".length)), 0x01000193) >>> 0, 0x811c9dc5);
      expect([nodes.length, Math.ceil(nodes.length / row.grant), root.height - 1, order]).toEqual([row.layers, row.turns, row.deepest, row.order]);
    });
  }
});
