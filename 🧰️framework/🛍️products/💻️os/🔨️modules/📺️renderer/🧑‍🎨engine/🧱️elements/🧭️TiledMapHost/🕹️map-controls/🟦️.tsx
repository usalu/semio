/** 🕹️ TiledMapHost controls: the zoom, whole world, own position and remove mark buttons, with the progress and refusals of the position reading. */
import { Icon, SharedBorderRow, useLabel, useUiTranslation } from "@semio-tech/ui-react";
import type { IconName } from "@semio-tech/ui-react";
import { formatLength } from "../📏️map-geodesy/🟦️.ts";
import { MAP_CHIP_CONTRAST_CLASS } from "../🫵️map-input/🟦️.ts";
import type { MapLocationState, MapNavigation } from "../🧭️map-navigation/🟦️.ts";

const STATE_LABELS = { idle: "ui.map.locating", locating: "ui.map.locating", denied: "ui.map.locationDenied", unavailable: "ui.map.locationUnavailable", timeout: "ui.map.locationTimeout" } as const satisfies Record<MapLocationState, string>;

function ControlButton({ control, icon, onPress, busy }: { control: "zoomIn" | "zoomOut" | "wholeWorld" | "myPosition" | "removeMark" | "dismiss" | "cancel"; icon: IconName; onPress: () => void; busy?: boolean }) {
  const label = useLabel(control === "dismiss" ? "ui.map.dismiss" : control === "cancel" ? "ui.map.cancelDraft" : `ui.map.${control}`);
  return (
    <button type="button" aria-label={String(label)} title={String(label)} aria-busy={busy || undefined} data-shared-border-cell="" data-map-control={control} onClick={onPress} className="flex size-8 shrink-0 cursor-pointer items-center justify-center hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring pointer-coarse:size-[44px]">
      <Icon icon={icon} size="small" />
    </button>
  );
}

export function MapControls({ navigation }: { navigation: MapNavigation }) {
  const { dismissLocation, locate, location, mark, setMark, showWorld, zoom } = navigation;
  const groupLabel = useLabel("ui.map.controls");
  const stateLabel = useLabel(STATE_LABELS[location]);
  const accuracyLabel = useLabel("ui.map.positionAccuracy", { value: formatLength(mark?.accuracy ?? 0, useUiTranslation().i18n.resolvedLanguage!) });
  const markedLabel = useLabel("ui.map.markedPlace", { name: mark?.label ?? "" });
  return (
    <div data-map-controls="" className="flex min-h-0 max-w-full flex-col items-end">
      <SharedBorderRow overlay="menu" orientation="vertical" role="group" aria-label={String(groupLabel)} className={`pointer-events-auto min-h-0 overflow-y-auto overscroll-contain ${MAP_CHIP_CONTRAST_CLASS}`}>
        <ControlButton control="zoomIn" icon="plus" onPress={() => zoom(1)} />
        <ControlButton control="zoomOut" icon="minus" onPress={() => zoom(-1)} />
        <ControlButton control="wholeWorld" icon="globe" onPress={showWorld} />
        <ControlButton control="myPosition" icon="crosshair" busy={location === "locating"} onPress={() => void locate()} />
        {mark ? <ControlButton control="removeMark" icon="x" onPress={() => setMark(null)} /> : null}
      </SharedBorderRow>
      {location !== "idle" ? (
        <SharedBorderRow overlay="menu" wrap data-map-location={location} className={`pointer-events-auto max-w-full shrink-0 text-xs ${MAP_CHIP_CONTRAST_CLASS}`}>
          <span role="status" data-shared-border-cell="" className="flex max-w-full items-center px-single py-1 [overflow-wrap:anywhere]">{stateLabel}</span>
          <ControlButton control={location === "locating" ? "cancel" : "dismiss"} icon="x" onPress={dismissLocation} />
        </SharedBorderRow>
      ) : null}
      <p role="status" aria-live="polite" data-map-mark-status="" className="sr-only">{!mark ? "" : mark.accuracy === undefined ? markedLabel : accuracyLabel}</p>
    </div>
  );
}
