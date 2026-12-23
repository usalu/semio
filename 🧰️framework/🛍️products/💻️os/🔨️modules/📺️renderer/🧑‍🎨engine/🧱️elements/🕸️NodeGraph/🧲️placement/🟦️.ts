/** 🧲️ Where nodes may land and what a drop means: the nearest free position that overlaps nothing, the adjusted offset of a released drag, and the rows that insert a node into the wire it was dropped on.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. Node positions are centres in world units, as in `NodeGraphScene`.
 */

import { type AppCatalogueConversion, type NodeGraphEdgeRecord, type NodeGraphNodeRecord } from "@semio-tech/framework";
import { portHandleId, portValueTypes, portValueTypesConnectable } from "../🧰️graph-core/🟦️.ts";

/** ↔️ The free space a placed node keeps around itself. */
export const NODE_GRAPH_PLACEMENT_GAP = 16;

export type GraphBox = { readonly x: number; readonly y: number; readonly width: number; readonly height: number };

/** 💥️ Whether two centred boxes come closer than `gap`. */
export function graphBoxesOverlap(left: GraphBox, right: GraphBox, gap = 0): boolean {
  return Math.abs(left.x - right.x) * 2 < left.width + right.width + gap * 2 && Math.abs(left.y - right.y) * 2 < left.height + right.height + gap * 2;
}

function collides(moving: readonly GraphBox[], fixed: readonly GraphBox[], dx: number, dy: number, gap: number): boolean {
  return moving.some((box) => fixed.some((other) => graphBoxesOverlap({ ...box, x: box.x + dx, y: box.y + dy }, other, gap)));
}

/** 🧭️ The smallest rigid offset at which none of the `moving` boxes comes within `gap` of a `fixed` one; zero when they do not overlap where they are. */
export function freeGraphOffset(moving: readonly GraphBox[], fixed: readonly GraphBox[], gap: number = NODE_GRAPH_PLACEMENT_GAP): { readonly dx: number; readonly dy: number } {
  if (!collides(moving, fixed, 0, 0, 0)) return { dx: 0, dy: 0 };
  const extent = moving.reduce((most, box) => Math.max(most, box.width, box.height), 0) + gap;
  const low = { x: Math.min(...moving.map((box) => box.x)), y: Math.min(...moving.map((box) => box.y)) };
  const high = { x: Math.max(...moving.map((box) => box.x)), y: Math.max(...moving.map((box) => box.y)) };
  for (let radius = extent; ; radius *= 2) {
    const near = fixed.filter((box) => box.x + box.width / 2 >= low.x - radius - extent && box.x - box.width / 2 <= high.x + radius + extent && box.y + box.height / 2 >= low.y - radius - extent && box.y - box.height / 2 <= high.y + radius + extent);
    const xs = new Set([0]);
    const ys = new Set([0]);
    for (const box of moving) {
      for (const other of near) {
        const reachX = (box.width + other.width) / 2 + gap;
        const reachY = (box.height + other.height) / 2 + gap;
        for (const offset of [other.x - reachX - box.x, other.x + reachX - box.x]) if (Math.abs(offset) <= radius) xs.add(offset);
        for (const offset of [other.y - reachY - box.y, other.y + reachY - box.y]) if (Math.abs(offset) <= radius) ys.add(offset);
      }
    }
    const candidates: { dx: number; dy: number }[] = [];
    for (const dx of xs) for (const dy of ys) candidates.push({ dx, dy });
    candidates.sort((left, right) => left.dx * left.dx + left.dy * left.dy - (right.dx * right.dx + right.dy * right.dy) || right.dx - left.dx || right.dy - left.dy);
    const found = candidates.find((candidate) => !collides(moving, fixed, candidate.dx, candidate.dy, gap));
    if (found) return found;
  }
}

/** 📍️ The free position nearest to where a new box of this size was asked for. */
export function freeGraphPosition(box: GraphBox, fixed: readonly GraphBox[], gap: number = NODE_GRAPH_PLACEMENT_GAP): { readonly x: number; readonly y: number } {
  const offset = freeGraphOffset([box], fixed, gap);
  return { x: box.x + offset.dx, y: box.y + offset.dy };
}

/** 🫳️ Rewrites the `move` rows of a released drag so the dropped nodes land free, in the same batch and so in the same undo step. */
export function freeDroppedMoves(rows: readonly Record<string, unknown>[], nodes: readonly NodeGraphNodeRecord[]): readonly Record<string, unknown>[] {
  return rows.map((row) => {
    if (row.operation !== "move" || !Array.isArray(row.nodeIds)) return row;
    const moved = new Set(row.nodeIds as readonly string[]);
    const dx = Number(row.dx);
    const dy = Number(row.dy);
    const dropped = nodes.filter((node) => moved.has(node.id)).map((node) => ({ x: node.x + dx, y: node.y + dy, width: node.width, height: node.height }));
    const offset = dropped.length === 0 ? { dx: 0, dy: 0 } : freeGraphOffset(dropped, nodes.filter((node) => !moved.has(node.id)));
    return offset.dx === 0 && offset.dy === 0 ? row : { ...row, dx: dx + offset.dx, dy: dy + offset.dy };
  });
}

/** 🪡️ The rows that put the unconnected node `nodeId` into the wire `edgeId`: cut it, feed the node from its source and feed its target from the node. Empty when the node is already wired, the wire touches it or no compatible port pair exists. */
export function insertOnWireRows(nodes: readonly NodeGraphNodeRecord[], edges: readonly NodeGraphEdgeRecord[], nodeId: string, edgeId: string, conversions: readonly AppCatalogueConversion[] = []): readonly Record<string, string>[] {
  const node = nodes.find((entry) => entry.id === nodeId);
  const edge = edges.find((entry) => entry.id === edgeId);
  if (!node || !edge || edge.sourceNodeId === nodeId || edge.targetNodeId === nodeId || edges.some((entry) => entry.sourceNodeId === nodeId || entry.targetNodeId === nodeId)) return [];
  const source = nodes.find((entry) => entry.id === edge.sourceNodeId)?.outputs.find((port) => portHandleId(port) === edge.sourcePortId);
  const target = nodes.find((entry) => entry.id === edge.targetNodeId)?.inputs.find((port) => portHandleId(port) === edge.targetPortId);
  const input = node.inputs.find((port) => portValueTypesConnectable(portValueTypes(source), portValueTypes(port), conversions));
  const output = node.outputs.find((port) => portValueTypesConnectable(portValueTypes(port), portValueTypes(target), conversions));
  if (!input || !output) return [];
  return [
    { operation: "disconnect", synapseId: edge.id },
    { operation: "connect", sourceNodeId: edge.sourceNodeId, sourcePortId: edge.sourcePortId, targetNodeId: nodeId, targetPortId: portHandleId(input) },
    { operation: "connect", sourceNodeId: nodeId, sourcePortId: portHandleId(output), targetNodeId: edge.targetNodeId, targetPortId: edge.targetPortId }
  ];
}

/** 📐️ The box a node not yet measured is assumed to take when a free spot is looked for. */
export const NODE_GRAPH_NEW_NODE_SIZE = { width: 96, height: 60 } as const;

/** 🧵️ The wire the box of `nodeId` lies on after moving by the offset: the one whose drawn curve passes closest to the box centre through the box. Wires touching the node are ignored. */
export function wireUnderNode(nodes: readonly NodeGraphNodeRecord[], edges: readonly NodeGraphEdgeRecord[], nodeId: string, dx: number, dy: number): string | null {
  const byId = new Map(nodes.map((node) => [node.id, node]));
  const node = byId.get(nodeId);
  if (!node) return null;
  const centre = { x: node.x + dx, y: node.y + dy };
  let best: { id: string; distance: number } | null = null;
  for (const edge of edges) {
    const source = byId.get(edge.sourceNodeId);
    const target = byId.get(edge.targetNodeId);
    if (!source || !target || source.id === nodeId || target.id === nodeId) continue;
    const from = { x: source.x + source.width / 2, y: source.y };
    const to = { x: target.x - target.width / 2, y: target.y };
    const bend = Math.max(Math.abs(to.x - from.x) / 2, 24);
    for (let step = 0; step <= 64; step += 1) {
      const t = step / 64;
      const u = 1 - t;
      const x = u * u * u * from.x + 3 * u * u * t * (from.x + bend) + 3 * u * t * t * (to.x - bend) + t * t * t * to.x;
      const y = u * u * u * from.y + 3 * u * u * t * from.y + 3 * u * t * t * to.y + t * t * t * to.y;
      if (Math.abs(x - centre.x) * 2 > node.width || Math.abs(y - centre.y) * 2 > node.height) continue;
      const distance = (x - centre.x) ** 2 + (y - centre.y) ** 2;
      if (!best || distance < best.distance) best = { id: edge.id, distance };
    }
  }
  return best?.id ?? null;
}

/** 🫴️ The rows of one released drag: dropped nodes land free, and a single unwired node dropped on a wire is inserted into it, all in one batch and so one undo step. */
export function droppedNodeRows(rows: readonly Record<string, unknown>[], nodes: readonly NodeGraphNodeRecord[], edges: readonly NodeGraphEdgeRecord[], conversions: readonly AppCatalogueConversion[] = []): readonly Record<string, unknown>[] {
  const freed = freeDroppedMoves(rows, nodes);
  const [only, ...others] = freed.filter((row) => row.operation === "move");
  if (!only || others.length > 0 || !Array.isArray(only.nodeIds) || only.nodeIds.length !== 1) return freed;
  const nodeId = String(only.nodeIds[0]);
  const edgeId = wireUnderNode(nodes, edges, nodeId, Number(only.dx), Number(only.dy));
  return edgeId ? [...insertOnWireRows(nodes, edges, nodeId, edgeId, conversions), ...freed] : freed;
}
