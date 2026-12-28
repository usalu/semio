/** 📣️ Says in words which overlay features of a terrain are selected, as the map does. */
import { useLabel } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";

type Named = Readonly<{ id: string; name: string }>;

export function TerrainSelectionStatus({ features, selectedIds }: Readonly<{ features: readonly Named[]; selectedIds: readonly string[] }>): React.ReactElement {
  const had = React.useRef(false);
  had.current ||= selectedIds.length > 0;
  const at = features.findIndex(({ id }) => id === selectedIds[0]);
  const name = features[at]?.name;
  const one = useLabel(name ? "ui.map.featureSelected" : "ui.map.unnamedFeatureSelected", { name: name ?? "", position: at + 1, count: features.length });
  const many = useLabel("ui.map.featuresSelected", { count: selectedIds.length });
  const cleared = useLabel("ui.diagram.selectionCleared");
  return <p role="status" aria-live="polite" data-slot="terrain-selection-status" className="sr-only">{selectedIds.length > 1 ? many : selectedIds.length === 1 ? one : had.current ? cleared : ""}</p>;
}
