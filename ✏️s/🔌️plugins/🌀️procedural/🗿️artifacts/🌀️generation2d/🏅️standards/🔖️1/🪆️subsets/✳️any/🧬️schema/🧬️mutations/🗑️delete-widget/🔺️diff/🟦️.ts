/** 🔺️ generation2d delete-widget diff — mirrors `diff()` (…/🗑️delete-widget/🔺️diff/🦀️.rs), a sparse id-keyed removal of the widget and every synapse it carries. */
import type { DeleteWidget } from "../🦠️mutation/🟦️.ts";

export interface DeleteWidgetDiff {
  widgets: { removed: string[]; set: never[] };
  synapses: { removed: string[]; set: never[] };
}

export function diff(payload: DeleteWidget, baseSynapses: readonly { id: string; from: string; to: string }[]): DeleteWidgetDiff {
  return { widgets: { removed: [payload.id], set: [] }, synapses: { removed: baseSynapses.filter((synapse) => synapse.from === payload.id || synapse.to === payload.id).map((synapse) => synapse.id), set: [] } };
}
