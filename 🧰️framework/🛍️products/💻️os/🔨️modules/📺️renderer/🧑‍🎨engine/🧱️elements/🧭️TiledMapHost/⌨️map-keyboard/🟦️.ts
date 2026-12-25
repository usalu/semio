/** ⌨️ TiledMapHost feature keys: N/P and Page Down/Up step through the pickable features, Enter focuses, Escape clears, and the selection is announced. */
import { useCallback, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import { useLabel } from "@semio-tech/ui-react";
import { mapLayerIdsFlat, parseMapLayerIds } from "../📐️map-parsing/🟦️.ts";
import type { MapCore3 } from "../👆️map-pointer/🟦️.ts";

const FEATURE_STEP = new Map([["n", 1], ["N", 1], ["PageDown", 1], ["p", -1], ["P", -1], ["PageUp", -1]]);
/** ⌨️ The `aria-keyshortcuts` of the map canvas. */
export const MAP_KEY_SHORTCUTS = "ArrowUp ArrowDown ArrowLeft ArrowRight Plus - N P PageDown PageUp Enter Escape";

/** ♿️ Adds the feature keys to the camera keys and derives the live selection announcement. */
export function useMapKeyboard(core: MapCore3) {
  const { dispatch, emitFeatureSelection, onMapKeyDown, overlayIndex, scene } = core;
  const features = useMemo(() => [...overlayIndex.meta].flatMap(([kind, rows]) => [...rows].map(([id, meta]) => ({ id, kind, label: meta.label }))), [overlayIndex]);
  const selectionJson = scene?.selectionJson ?? "{}";
  const selected = useMemo(() => mapLayerIdsFlat(parseMapLayerIds(selectionJson)), [selectionJson]);
  const cursor = useRef<{ selectionJson: string; id: string | undefined }>({ selectionJson: "", id: undefined });
  const hadSelection = useRef(false);
  hadSelection.current ||= selected.length > 0;

  const current = useMemo(() => features.findIndex(({ id }) => id === selected[0]), [features, selected]);
  const name = features[current]?.label;
  const singleLabel = useLabel(name ? "ui.map.featureSelected" : "ui.map.unnamedFeatureSelected", { name: name ?? "", position: current + 1, count: features.length });
  const manyLabel = useLabel("ui.map.featuresSelected", { count: selected.length });
  const clearedLabel = useLabel("ui.diagram.selectionCleared");
  const announcement = selected.length > 1 ? manyLabel : selected.length === 1 ? singleLabel : hadSelection.current ? clearedLabel : "";

  const onKeyDown = useCallback((event: Parameters<typeof onMapKeyDown>[0]): void => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const at = cursor.current.selectionJson === selectionJson ? cursor.current.id : selected[0];
    const step = FEATURE_STEP.get(event.key);
    const index = features.findIndex(({ id }) => id === at);
    if (step !== undefined && features.length > 0) {
      const next = features[index < 0 ? (step > 0 ? 0 : features.length - 1) : (index + step + features.length) % features.length];
      cursor.current = { selectionJson, id: next.id };
      emitFeatureSelection([next.id], "replace", "pick");
    } else if (event.key === "Enter" && index >= 0) {
      dispatch("focusFeature", { featureId: features[index].id, featureKind: features[index].kind });
    } else if (event.key === "Escape" && at !== undefined) {
      cursor.current = { selectionJson, id: undefined };
      emitFeatureSelection([], "replace", "pick");
    } else {
      onMapKeyDown(event);
      return;
    }
    event.preventDefault();
    event.stopPropagation();
  }, [dispatch, emitFeatureSelection, features, onMapKeyDown, selected, selectionJson]);

  return { announcement, onKeyDown };
}
