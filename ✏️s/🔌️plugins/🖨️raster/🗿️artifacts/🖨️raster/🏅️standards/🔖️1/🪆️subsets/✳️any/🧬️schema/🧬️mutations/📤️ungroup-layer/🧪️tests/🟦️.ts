/** 🧪️ The ungroup replay against the committed vector and the concurrent cases, with `d3-hierarchy` as the third-party witness
 * that the set of leaf layers never shrinks. */
import { describe, expect, test } from "bun:test";
import { hierarchy } from "d3-hierarchy";
import { parseUngroupLayer, releasedTransform, ungroupLayer, type UngroupNode } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import before from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/📸️snapshot/⬅️before/🔣️.json";
import after from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/📸️snapshot/➡️after/🔣️.json";
import mutation from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/📤️ungroup-layer/📤️releases/🦠️mutation/🔣️.json";

const identity = { x: 0, y: 0, a: 1, b: 0, c: 0, d: 1 };
const leaves = (layers: readonly UngroupNode[]) => hierarchy<UngroupNode>({ id: "root", kind: "group", children: [...layers] }).leaves().map(node => node.data.id).filter(id => id !== "root" && id !== "frame").sort();

function start(): UngroupNode[] {
  const pixel = (id: string, x: number, y: number): UngroupNode => ({ id, kind: "pixel", transform: { ...identity, x, y }, mask: null });
  return [{ id: "frame", kind: "group", transform: { ...identity, x: 10, y: 20 }, mask: null, children: [pixel("caption", 0, 0), pixel("sticker", 3, 4)] }, pixel("backdrop", 0, 0)];
}

const outline = (layers: readonly UngroupNode[]): string =>
  layers.map(layer => `${layer.id}(${layer.transform!.x},${layer.transform!.y})${layer.children ? `[${outline(layer.children)}]` : ""}`).join(" ");

type Peer = (typeof fixture.cases)[number]["peer"];

function applyPeer(layers: UngroupNode[], peer: Peer): UngroupNode[] {
  if (peer.mutation === "ungroupLayer") return ungroupLayer(layers, { layerId: peer.layerId! }) ?? layers;
  if (peer.mutation === "createLayer") {
    const node = structuredClone(peer.layer) as unknown as UngroupNode;
    const group = layers.find(layer => layer.id === peer.parentId);
    return group ? layers.map(layer => (layer === group ? { ...layer, children: layer.children!.toSpliced(peer.index!, 0, node) } : layer)) : [...layers, node];
  }
  const moving = layers.find(layer => layer.id === peer.layerId)!;
  const rest = layers.filter(layer => layer !== moving);
  if (!moving) return layers;
  if (peer.parentId == null) return rest.toSpliced(peer.index!, 0, moving);
  if (!rest.some(layer => layer.id === peer.parentId)) return layers;
  return rest.map(layer => (layer.id === peer.parentId ? { ...layer, children: layer.children!.toSpliced(peer.index!, 0, moving) } : layer));
}

describe("ungroup-layer", () => {
  test("the committed vector", () => {
    expect(ungroupLayer(before.layers as unknown as UngroupNode[], parseUngroupLayer(mutation))).toEqual(after.layers as unknown as UngroupNode[]);
  });

  test("a missing group and a layer that is no group are refused", () => {
    expect(ungroupLayer(start(), { layerId: "gone" })).toBeUndefined();
    expect(ungroupLayer(start(), { layerId: "backdrop" })).toBeUndefined();
    expect(releasedTransform(identity, { ...identity, x: 5 })).toEqual({ ...identity, x: 5 });
  });

  test.each(fixture.cases)("$name keeps every layer in both arrival orders", ({ peer, ungroupFirst, peerFirst }) => {
    const first = applyPeer(ungroupLayer(start(), { layerId: "frame" })!, peer);
    const moved = applyPeer(start(), peer);
    const second = ungroupLayer(moved, { layerId: "frame" }) ?? moved;
    expect(outline(first)).toBe(ungroupFirst.merged);
    expect(outline(second)).toBe(peerFirst.merged);
    const expected = peer.mutation === "createLayer" ? ["backdrop", "caption", "fresh", "sticker"] : ["backdrop", "caption", "sticker"];
    expect(leaves(first)).toEqual(expected);
    expect(leaves(second)).toEqual(expected);
  });
});
