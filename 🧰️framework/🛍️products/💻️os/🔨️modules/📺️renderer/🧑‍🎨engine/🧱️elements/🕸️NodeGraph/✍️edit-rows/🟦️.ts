/** ✍️ The edit rows a surface only sends when its scene opts in through `capabilitiesJson.editRows`.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. The engine-drawn gestures read the same declaration in Rust.
 */

import type { WireDrop } from "../🪢️wire-drop/🧬️contract/🟦️.ts";

export type NodeGraphEditRowOptIn = {
  readonly insert: boolean;
  readonly insertWired: { readonly neuronKind: string; readonly inputPortId?: string; readonly outputPortId?: string } | null;
  readonly delete: boolean;
};

const NONE: NodeGraphEditRowOptIn = { insert: false, insertWired: null, delete: false };

const record = (value: unknown): Record<string, unknown> => (value && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : {});
const text = (value: unknown): string | undefined => (typeof value === "string" && value.length > 0 ? value : undefined);

/** ✅️ What a scene declares; a scene that is not editable opts in to nothing. */
export function editRowOptIn(capabilitiesJson: string | undefined, editable: boolean): NodeGraphEditRowOptIn {
  if (!editable || !capabilitiesJson) return NONE;
  let declared: Record<string, unknown>;
  try {
    declared = record(record(JSON.parse(capabilitiesJson)).editRows);
  } catch {
    return NONE;
  }
  const wired = record(declared.insertWired);
  const neuronKind = text(wired.neuronKind);
  return {
    insert: declared.insert === true,
    insertWired: neuronKind ? { neuronKind, inputPortId: text(wired.inputPortId), outputPortId: text(wired.outputPortId) } : null,
    delete: declared.delete === true,
  };
}

/** 🛍️ The `insert` row of a palette payload dropped at a world point; `null` when not declared or it names no node kind. */
export function paletteInsertRow(optIn: NodeGraphEditRowOptIn, payload: string, world: { readonly x: number; readonly y: number }): Record<string, unknown> | null {
  if (!optIn.insert) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(payload);
  } catch {}
  const object = parsed && typeof parsed === "object" && !Array.isArray(parsed) ? record(parsed) : null;
  const kind = object ? text(object.kind) : payload.trim();
  if (!kind) return null;
  return { operation: "insert", kind, neuronKind: (object && text(object.neuronKind)) || "", x: world.x, y: world.y };
}

/** 🪢️ The declared `insertWired` row of a wire released on empty canvas; `null` when not declared for that side. */
export function declaredWireRow(optIn: NodeGraphEditRowOptIn, drop: Pick<WireDrop, "node" | "port" | "direction" | "x" | "y">): Record<string, unknown> | null {
  const declared = optIn.insertWired;
  const newPortId = declared && (drop.direction === "output" ? declared.inputPortId : declared.outputPortId);
  return declared && newPortId ? { operation: "insertWired", neuronKind: declared.neuronKind, x: drop.x, y: drop.y, nodeId: drop.node, portId: drop.port, direction: drop.direction, newPortId } : null;
}

/** 🗑️ The `delete` row of a selection; `null` when not declared or nothing is selected. */
export function selectionDeleteRow(optIn: NodeGraphEditRowOptIn, nodeIds: readonly string[], synapseIds: readonly string[]): Record<string, unknown> | null {
  return optIn.delete && nodeIds.length + synapseIds.length > 0 ? { operation: "delete", nodeIds: [...nodeIds], synapseIds: [...synapseIds] } : null;
}
