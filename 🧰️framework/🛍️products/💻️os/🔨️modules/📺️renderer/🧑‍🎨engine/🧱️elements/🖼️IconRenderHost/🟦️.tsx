// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/IconRenderHost/component.tsx
/** 🖼️ `IconRenderHost` — renders an icon-render scene: offscreen GLB shot preview inside a shot
 * frame, see https://developer.mozilla.org/en-US/docs/Web/SVG. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { IconShotFrame, useLabel, type IconRenderRequest } from "@semio-tech/ui-react";
import { HostActivity } from "../⏳️HostActivity/🟦️.tsx";
import { offerDrawnPictureV1 } from "./🖨️drawn-picture/🟦️.ts";
import { renderIconRequest } from "./🚚️request/🟦️.ts";
import { DrawingSheetView } from "./🔍️sheet-view/🟦️.tsx";
import { opaqueSheetColor, rasterTooCoarse } from "./🔍️sheet-view/🧮️math/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️IconRenderHost
//#region IconRenderHost
export function IconRenderHost({ node }: ComponentSceneHostProps) {
  const scene = node.iconRender;
  const requestJson = scene?.requestJson;
  const request = useMemo<IconRenderRequest | null>(() => {
    if (!requestJson) return null;
    try {
      return JSON.parse(requestJson) as IconRenderRequest;
    } catch {
      return null;
    }
  }, [requestJson]);
  const [preview, setPreview] = useState<{ dataUrl: string; request: IconRenderRequest; surfaceId: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [progress, setProgress] = useState<{ completed: number; total: number } | null>(null);
  const [cancelled, setCancelled] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const rendering = useRef<AbortController | null>(null);
  const [sharp, setSharp] = useState<{ dataUrl: string; request: IconRenderRequest } | null>(null);
  const [coarse, setCoarse] = useState(false);
  const [sharpening, setSharpening] = useState<{ completed: number; total: number } | null>(null);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const iconShotLabel = useLabel("ui.host.iconShot");
  const renderingLabel = useLabel("ui.host.rendering");
  const failedLabel = useLabel("ui.host.iconRenderFailed");
  const cancelLabel = useLabel("ui.common.cancel");
  const cancelledLabel = useLabel("ui.host.iconRenderCancelled");
  const retryLabel = useLabel("ui.common.retry");
  useEffect(() => {
    setError(null);
    setProgress(null);
    setCancelled(false);
    if (!request) {
      setPreview(null);
      return;
    }
    const controller = new AbortController();
    rendering.current = controller;
    const frame = requestAnimationFrame(() => {
      if (controller.signal.aborted) return;
      void renderIconRequest(request, controller.signal, (completed, total) => {
        if (!controller.signal.aborted) setProgress({ completed, total });
      }, { rasterPreview: true })
        .then((result) => {
          if (!controller.signal.aborted) setPreview({ dataUrl: result.dataUrl, request, surfaceId: node.surfaceId });
        })
        .catch((renderError: unknown) => {
          if (!controller.signal.aborted) setError(renderError instanceof Error ? renderError.message : String(renderError));
        });
    });
    return () => {
      cancelAnimationFrame(frame);
      controller.abort();
      if (rendering.current === controller) rendering.current = null;
    };
  }, [request, node.surfaceId, attempt]);
  const host = useRef<HTMLDivElement | null>(null);
  const finished = preview?.request === request && preview?.surfaceId === node.surfaceId ? preview.dataUrl : null;
  useEffect(() => {
    const instance = host.current?.closest<HTMLElement>("[data-surface-session-instance-id]")?.dataset.surfaceSessionInstanceId;
    return request && instance && error === null && !cancelled ? offerDrawnPictureV1(instance, node.surfaceId, finished) : undefined;
  }, [request, node.surfaceId, finished, error, cancelled]);
  const sharpened = sharp !== null && sharp.request === preview?.request;
  useEffect(() => {
    if (!request || !coarse || sharpened || preview?.request !== request) return;
    const controller = new AbortController();
    rendering.current = controller;
    setSharpening({ completed: 0, total: 1 });
    void renderIconRequest(request, controller.signal, (completed, total) => {
      if (!controller.signal.aborted) setSharpening({ completed, total });
    })
      .then((result) => {
        if (controller.signal.aborted) return;
        setSharp({ dataUrl: result.dataUrl, request });
        setSharpening(null);
      })
      .catch((renderError: unknown) => {
        if (!controller.signal.aborted) setError(renderError instanceof Error ? renderError.message : String(renderError));
      });
    return () => {
      controller.abort();
      setSharpening(null);
    };
  }, [request, coarse, sharpened, preview]);
  if (!scene || !request) {
    return <div className="flex h-full items-center justify-center text-sm opacity-60">{emptySceneLabel}</div>;
  }
  const shown = preview?.surfaceId === node.surfaceId ? preview : null;
  const drawn = shown?.request ?? request;
  const color = opaqueSheetColor(drawn.background, drawn.drawing?.background !== false);
  const retry = { label: retryLabel, run: () => setAttempt(previous => previous + 1) };
  const cancel = { label: cancelLabel, run: () => {
    rendering.current?.abort();
    setCancelled(true);
  } };
  const progressed = sharpening ?? progress;
  const status = error !== null ? (
    <HostActivity error message={failedLabel} detail={error} action={retry} />
  ) : cancelled ? (
    <HostActivity message={cancelledLabel} action={retry} />
  ) : shown?.request === request && !sharpening ? null : (
    <HostActivity message={renderingLabel} progress={{ label: renderingLabel, value: progressed?.completed, max: progressed?.total }} action={cancel} />
  );
  const sheet = { width: drawn.width, height: drawn.height, resolution: drawn.resolution };
  return (
    <div ref={host} className="semio-icon-render-host absolute inset-0 flex flex-col" data-surface-id={node.surfaceId}>
      <DrawingSheetView sheet={sheet} sheetKey={`${node.surfaceId}:${(drawn.width / drawn.height).toFixed(4)}`} color={color} overlay={status}>
        {({ placement, settledWidth, settledHeight, paper }) => (
          <IconShotFrame background={paper} height={drawn.height} shape={drawn.shape ?? "rectangle"} width={drawn.width} placement={placement}>
            {shown ? (
              <SheetImage
                alt={scene.footer ?? iconShotLabel}
                src={sharp?.request === shown.request ? sharp.dataUrl : shown.dataUrl}
                placement={placement}
                settledWidth={settledWidth}
                settledHeight={settledHeight}
                shotWidth={drawn.format === "png" ? drawn.width : 0}
                onCoarse={setCoarse}
              />
            ) : null}
          </IconShotFrame>
        )}
      </DrawingSheetView>
      {scene.footer ? <div data-icon-shot-footer="" className="shrink-0 px-3 pb-2 text-center text-xs opacity-60">{scene.footer}</div> : null}
    </div>
  );
}

/** 🖼️ The drawing on its sheet. While a zoom gesture runs the settled picture is only scaled; at rest it is laid out, and so
 * rasterized, at its real size. */
function SheetImage({ alt, src, placement, settledWidth, settledHeight, shotWidth, onCoarse }: Readonly<{ alt: string; src: string; placement?: { width: number; height: number }; settledWidth?: number; settledHeight?: number; shotWidth: number; onCoarse: (coarse: boolean) => void }>) {
  const [raster, setRaster] = useState(0);
  useEffect(() => onCoarse(rasterTooCoarse(raster, shotWidth, settledWidth ?? 0, window.devicePixelRatio)), [raster, shotWidth, settledWidth, onCoarse]);
  const scaled = placement && settledWidth && settledHeight && (placement.width !== settledWidth || placement.height !== settledHeight);
  return (
    <img
      alt={alt}
      src={src}
      draggable={false}
      className="block h-full w-full max-w-none object-contain"
      style={scaled ? { width: settledWidth, height: settledHeight, transformOrigin: "0 0", transform: `scale(${placement.width / settledWidth}, ${placement.height / settledHeight})`, willChange: "transform" } : undefined}
      onLoad={(event) => setRaster(event.currentTarget.naturalWidth)}
    />
  );
}
//#endregion IconRenderHost
//#endregion 🔖️IconRenderHost
