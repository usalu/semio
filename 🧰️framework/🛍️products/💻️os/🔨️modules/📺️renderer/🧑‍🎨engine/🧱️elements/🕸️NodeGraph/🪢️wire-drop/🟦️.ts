/** 🪢️ A new wire released where there is nothing: what the engine reports, which operators can take it, and the edit row that adds and wires one.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. The engine's result is `semio.dag.wire-drop/v1`.
 */

import type { AppCatalogueConversion, NodeGraphOperatorChannelRecord, NodeGraphOperatorRecord } from "@semio-tech/framework";
import type { FlowCatalogueGroup, FlowCatalogueItem, FlowCatalogueSection } from "../🪄️catalogue-spotlight/🟦️.tsx";
import { portValueTypesConnectable } from "../🧰️graph-core/🟦️.ts";

export type WireDrop = {
  readonly node: string;
  readonly port: string;
  readonly direction: "input" | "output";
  readonly x: number;
  readonly y: number;
  readonly screenX: number;
  readonly screenY: number;
  readonly valueTypes: readonly string[];
};

/** 📖️ The drop the engine reported, or `null` when there is none. */
export function parseWireDrop(json: string): WireDrop | null {
  let value: unknown;
  try {
    value = JSON.parse(json);
  } catch {
    return null;
  }
  if (!value || typeof value !== "object") return null;
  const drop = value as Partial<WireDrop>;
  const numbers = [drop.x, drop.y, drop.screenX, drop.screenY];
  if (!drop.node || !drop.port || (drop.direction !== "input" && drop.direction !== "output") || !numbers.every(Number.isFinite)) return null;
  return { ...(drop as WireDrop), valueTypes: Array.isArray(drop.valueTypes) ? drop.valueTypes : [] };
}

/** 🔌️ The port of a new `operator` node the dropped wire lands on: its first fitting one, or `null` when it has none. */
export function wireDropPort(operator: NodeGraphOperatorRecord, drop: Pick<WireDrop, "direction" | "valueTypes">, conversions: readonly AppCatalogueConversion[] = []): string | null {
  const forward = drop.direction === "output";
  const channels = forward ? operator.inputs : operator.outputs;
  const variadic = forward ? operator.variadicInput : operator.variadicOutput;
  const fits = (channel: NodeGraphOperatorChannelRecord | undefined) => {
    const types = channel?.valueTypes ?? [];
    return forward ? portValueTypesConnectable(drop.valueTypes, types, conversions) : portValueTypesConnectable(types, drop.valueTypes, conversions);
  };
  if (variadic) return variadic.min > 0 && fits(channels[0]) ? "0" : null;
  return channels.find((channel) => channel.name !== "*" && fits(channel))?.name ?? null;
}

/** 🗂️ The catalogue narrowed to the operators a dropped wire can be wired to; emptied groups and sections are left out. */
export function wireDropSections(sections: readonly FlowCatalogueSection[], operators: readonly NodeGraphOperatorRecord[], drop: Pick<WireDrop, "direction" | "valueTypes">, conversions: readonly AppCatalogueConversion[] = []): FlowCatalogueSection[] {
  const fitting = new Set(operators.filter((operator) => wireDropPort(operator, drop, conversions) !== null).map((operator) => operator.id));
  const items = (list: readonly FlowCatalogueItem[] | undefined) => (list ?? []).filter((item) => item.kind === "neuron" && item.neuronKind !== undefined && fitting.has(item.neuronKind));
  const groups = (list: readonly FlowCatalogueGroup[] | undefined): FlowCatalogueGroup[] =>
    (list ?? [])
      .map((group) => ({ ...group, items: items(group.items), groups: groups(group.groups) }))
      .filter((group) => group.items.length > 0 || group.groups.length > 0);
  return sections.map((section) => ({ ...section, items: items(section.items), groups: groups(section.groups) })).filter((section) => section.items.length > 0 || section.groups.length > 0);
}

/** ✍️ The `insertWired` row that adds `neuronKind` at a graph position and wires it to the dropped wire's port; `null` when it cannot take the wire. */
export function wireDropRow(drop: WireDrop, operators: readonly NodeGraphOperatorRecord[], neuronKind: string, position: { readonly x: number; readonly y: number }, conversions: readonly AppCatalogueConversion[] = []): Record<string, unknown> | null {
  const operator = operators.find((candidate) => candidate.id === neuronKind);
  const newPortId = operator ? wireDropPort(operator, drop, conversions) : null;
  return newPortId === null ? null : { operation: "insertWired", neuronKind, x: position.x, y: position.y, nodeId: drop.node, portId: drop.port, direction: drop.direction, newPortId };
}
