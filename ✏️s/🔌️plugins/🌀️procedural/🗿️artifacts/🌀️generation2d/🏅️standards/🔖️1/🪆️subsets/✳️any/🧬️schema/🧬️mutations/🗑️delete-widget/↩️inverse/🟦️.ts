/** ↩️ generation2d delete-widget inverse — mirrors `inverse()` (…/🗑️delete-widget/↩️inverse/🦀️.rs): the widget at its captured BASE index and every synapse it carried, rows listed reversed (applied last to first), or a no-op when the id was already absent. */
import type { DeleteWidget } from "../🦠️mutation/🟦️.ts";
import type { CreateWidget, Widget } from "../../🌱️create-widget/🦠️mutation/🟦️.ts";
import type { ConnectSynapse, SynapseSpec } from "../../🔗️connect-synapse/🦠️mutation/🟦️.ts";

export function inverse(payload: DeleteWidget, baseWidget: { index: bigint; widget: Widget } | undefined, baseSynapses: readonly SynapseSpec[]): Array<ConnectSynapse | CreateWidget> {
  if (!baseWidget) return [];
  const carried = baseSynapses.flatMap((synapse, index) => (synapse.from === payload.id || synapse.to === payload.id ? [{ index: BigInt(index), synapse }] : []));
  return [...carried.reverse(), { index: baseWidget.index, widget: baseWidget.widget }];
}
