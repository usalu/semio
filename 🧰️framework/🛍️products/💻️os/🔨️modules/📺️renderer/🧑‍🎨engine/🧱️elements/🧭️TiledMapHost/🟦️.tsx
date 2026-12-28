// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/TiledMapHost/component.tsx
/** 🗺️ `TiledMapHost` — tiled-map `ComponentSceneHost`: drives the map wasm session
 * (raster/vector tile fetch+cache, marquee/click feature selection, camera pan/zoom, hover popup)
 * through a demand-scheduled render loop, reusing `World3dHost`'s window-instance context and
 * `🟦️Interpreter`'s surface context-menu plumbing. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useLocalDocumentOwnerV1 } from "../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useContext, useId, useMemo, useState } from "../⚛️react-port/🟦️.ts";
import { PaneOverlay } from "../📍️PaneOverlay/🟦️.tsx";
import { Button, cn, SharedBorderRow, Icon, ContextMenuController, SelectionMarquee, useLabel, useWindowChromeInsetVariables } from "@semio-tech/ui-react";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { useMapState } from "./🧰️map-state/🟦️.ts";
import { useMapRenderEffects } from "./🎞️map-render-effects/🟦️.ts";
import { useMapPointer, type MapCore3 } from "./👆️map-pointer/🟦️.ts";
import { MAP_KEY_SHORTCUTS, useMapKeyboard } from "./⌨️map-keyboard/🟦️.ts";
import { MapAttribution } from "./🧾️map-attribution/🟦️.tsx";
import { MapTileNotice } from "./🚦️tile-notice/🟦️.tsx";
import { MapPlaceFinder } from "./🔍️place-finder/🟦️.tsx";
import { createPhotonGeocoder } from "./🌐️geocoder/🟦️.ts";
import { mapExtentAround, useMapNavigation } from "./🧭️map-navigation/🟦️.ts";
import { MapControls } from "./🕹️map-controls/🟦️.tsx";
import { MapPlaceMark } from "./📌️place-mark/🟦️.tsx";
import { MapOverlayColumn } from "./🎛️map-actions/🟦️.tsx";
import { MapEditingLayer } from "./🛠️map-editing/🟦️.tsx";
import { MAP_CHIP_CONTRAST_CLASS, MAP_LINE_CONTRAST_CLASS } from "./🫵️map-input/🟦️.ts";
import { isMapPathTool } from "./🖊️map-draw/🟦️.ts";
import type { MapRenderMode } from "./📐️map-parsing/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️TiledMapHost
//#region TiledMapHost
const PLACE_REACH_METRES = 200;
const geocoder = createPhotonGeocoder();

export function TiledMapHost(props: ComponentSceneHostProps) {
  const owner = useLocalDocumentOwnerV1();
  const windowId = useContext(WindowInstanceIdContext);
  const key = JSON.stringify([owner?.id, windowId, props.node.controllerId, props.node.surfaceId]);
  return <MapPane key={key} {...props} />;
}

function MapPane(props: ComponentSceneHostProps) {
  const core = {} as MapCore3;
  Object.assign(core, useMapState(props));
  Object.assign(core, useMapRenderEffects(core));
  Object.assign(core, useMapPointer(core));
  const { canvasRef, containerRef, contextMenu, contextMenuTitleLabel, dispatch, editingRef, emitFeatureSelection, emptySceneLabel, marqueeOverlay, movePreview, node, overlayIndex, popupFeature, popupRef, renderAttempt, rendererFailure, rendererUnavailable, retryRenderer, retryTiles, scene, setContextMenu, sourceAvailableLabel, tileStatus } = core;
  const { announcement, onKeyDown } = useMapKeyboard(core);
  const navigation = useMapNavigation(core);
  const [dock, setDock] = useState<HTMLDivElement | null>(null);
  const keyboardHelpId = useId();
  const mapLabel = useLabel("ui.map.surface");
  const keyboardHelpLabel = useLabel("ui.map.keyboardHelp");
  const canvasUnavailableLabel = useLabel("ui.host.canvasUnavailable");
  const retryLabel = useLabel("ui.common.retry");
  const drawHelpLabel = useLabel("ui.map.drawHelp");
  const places = useMemo(() => [...overlayIndex.meta].flatMap(([kind, rows]) => [...rows].map(([id, meta]) => ({ id, kind, captions: meta.label ? [meta.label] : [] }))), [overlayIndex]);

  useWindowChromeInsetVariables(containerRef, scene !== undefined && scene !== null);

  if (!scene) return <div className="semio-tiled-map-empty text-muted-foreground p-2 text-xs">{emptySceneLabel}</div>;

  const drawing = isMapPathTool(core.editing.tool);

  return (
    <div ref={containerRef} className="semio-tiled-map-host @container absolute inset-0 box-border min-h-0 min-w-0 overflow-hidden select-none" data-surface-id={node.surfaceId} data-controller-id={node.controllerId} data-window-instance-id={core.windowInstanceId || undefined} style={{ touchAction: "none" }}>
      <canvas key={renderAttempt} data-map-tool={core.editing.tool} data-selection-method={core.selectionMethod} ref={canvasRef} role="application" aria-label={mapLabel} aria-describedby={keyboardHelpId} aria-keyshortcuts={drawing ? `${MAP_KEY_SHORTCUTS} Space Backspace` : MAP_KEY_SHORTCUTS} aria-hidden={rendererUnavailable || undefined} tabIndex={rendererUnavailable ? -1 : 0} onKeyDown={(event) => { if (!editingRef.current?.key(event)) onKeyDown(event); }} style={rendererUnavailable ? { visibility: "hidden" } : undefined} className={cn("absolute inset-0 block size-full touch-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring", drawing && "cursor-crosshair")} />
      <p id={keyboardHelpId} className="sr-only">{keyboardHelpLabel}{drawing ? <> · {drawHelpLabel}</> : null}</p>
      <p role="status" aria-live="polite" data-map-announcement="" className="sr-only">{announcement}</p>
      {rendererUnavailable ? (
        <div className="absolute inset-0 z-20 flex items-center justify-center">
          <SharedBorderRow orientation="vertical" className="max-h-full max-w-full overflow-y-auto overscroll-contain bg-background text-center">
            <p role="alert" data-shared-border-cell="" data-map-renderer-failure={rendererFailure} className="m-0 shrink-0 px-single py-1 text-sm text-muted-foreground [overflow-wrap:anywhere]">{canvasUnavailableLabel}</p>
            <Button icon="rotate-ccw" text={retryLabel} onClick={retryRenderer} />
          </SharedBorderRow>
        </div>
      ) : null}
      {marqueeOverlay?.shape === "rect" ? <SelectionMarquee coverage={marqueeOverlay.coverage} shape="rect" rect={marqueeOverlay.rect} /> : null}
      {marqueeOverlay?.shape === "polygon" ? <SelectionMarquee coverage={marqueeOverlay.coverage} shape="polygon" points={marqueeOverlay.points} /> : null}
      {movePreview ? (
        <svg aria-hidden="true" data-map-move-preview="" className={`pointer-events-none absolute inset-0 z-10 size-full overflow-visible ${MAP_LINE_CONTRAST_CLASS}`} fill="none" stroke="var(--color-active-base)" strokeWidth={3} strokeDasharray="6 4">
          <g transform={`translate(${movePreview.offset.x} ${movePreview.offset.y})`}>
            {movePreview.points.length === 1 ? <circle cx={movePreview.points[0][0]} cy={movePreview.points[0][1]} r={8} /> : <polyline points={movePreview.points.map((point) => point.join(",")).join(" ")} />}
            {movePreview.holes.map((hole, index) => <polygon key={index} data-map-move-hole="" points={hole.map((point) => point.join(",")).join(" ")} />)}
          </g>
        </svg>
      ) : null}
      {rendererUnavailable ? null : (
        <>
          <MapEditingLayer core={core} control={editingRef} dock={dock} />
          {navigation.mark ? <MapPlaceMark core={core} mark={navigation.mark} /> : null}
          <MapOverlayColumn side="end">
            <MapTileNotice status={tileStatus} onRetry={retryTiles} />
            <MapPlaceFinder places={places} geocoder={geocoder} viewCentre={navigation.centre} onPick={({ id, kind }) => {
              navigation.setMark(null);
              emitFeatureSelection([id], "replace", "pick");
              dispatch("focusFeature", { featureId: id, featureKind: kind });
            }} onLocate={({ label, at, extent }) => {
              navigation.setMark({ label, at });
              navigation.showExtent(extent ?? mapExtentAround(at, PLACE_REACH_METRES));
            }} />
            <MapControls navigation={navigation} />
            <div ref={setDock} data-map-dock="" className="mt-auto flex min-h-0 max-w-full flex-col items-end" />
            <MapAttribution renderMode={scene.renderMode as MapRenderMode} />
          </MapOverlayColumn>
        </>
      )}
      <ContextMenuController title={contextMenuTitleLabel} open={!!contextMenu?.items.length} position={contextMenu?.position ?? null} items={contextMenu?.items ?? []} onOpenChange={open => { if (!open) setContextMenu(null); }} />
      {popupFeature && !rendererUnavailable ? (
        <PaneOverlay ref={popupRef} passive placement="above" width="max-content" className={MAP_CHIP_CONTRAST_CLASS}>
          {(() => {
            const meta = overlayIndex.meta.get(popupFeature.kind)?.get(popupFeature.id);
            const title = meta?.label ?? popupFeature.id;
            return (
              <div data-shared-border-cell="" className="flex min-w-0 max-w-56 items-start gap-single px-single py-1">
                {meta?.icon ? <Icon icon={meta.icon} size="small" className="mt-0.5 shrink-0" /> : null}
                <div className="min-w-0">
                  <div className="truncate text-sm font-medium">{title}</div>
                  {meta?.link ? <span className="text-xs text-secondary underline-offset-2">{sourceAvailableLabel}</span> : null}
                </div>
              </div>
            );
          })()}
        </PaneOverlay>
      ) : null}
    </div>
  );
}
//#endregion TiledMapHost
//#endregion 🔖️TiledMapHost
