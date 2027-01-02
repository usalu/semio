// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/IconRenderHost/component.tsx
/** 🖼️ `IconRenderHost` — renders an icon-render scene: offscreen GLB shot preview inside a shot
 * frame, see https://developer.mozilla.org/en-US/docs/Web/SVG. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { IconShotFrame, useLabel, type IconRenderRequest, type IconRenderResult } from "@semio-tech/ui-react";
import { HostActivity } from "../⏳️HostActivity/🟦️.tsx";
import { offerDrawnPictureV1 } from "./🖨️drawn-picture/🟦️.ts";
import { prepareIconRenderRequest } from "./🚚️request/🟦️.ts";
import { DrawingSheetView } from "./🔍️sheet-view/🟦️.tsx";
import { opaqueSheetColor, rasterTooCoarse } from "./🔍️sheet-view/🧮️math/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️IconRenderHost
//#region IconRenderHost
type Preview = Readonly<{ revision: number; dataUrl: string; request: IconRenderRequest; surfaceId: string; diagnostics?: IconRenderResult["diagnostics"] }>;
type RasterMeasurement = Readonly<{ src: string; coarse: boolean; ready: boolean }>;

export function IconRenderHost({ node }: ComponentSceneHostProps) {
  const scene = node.iconRender;
  const requestJson = scene?.requestJson;
  const sceneRequest = useMemo(() => {
    if (!requestJson) return null;
    try {
      return prepareIconRenderRequest(JSON.parse(requestJson));
    } catch {
      return "invalid" as const;
    }
  }, [requestJson]);
  const prepared = sceneRequest === "invalid" ? null : sceneRequest;
  const request = prepared?.request ?? null;
  const [preview, setPreview] = useState<Preview | null>(null);
  const previewRevision = useRef(0);
  const [error, setError] = useState<string | null>(null);
  const [decodeFailure, setDecodeFailure] = useState<{ preview: Preview; src: string } | null>(null);
  const [progress, setProgress] = useState<{ completed: number; total: number } | null>(null);
  const [cancelled, setCancelled] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const rendering = useRef<AbortController | null>(null);
  const sharpeningController = useRef<AbortController | null>(null);
  const [sharp, setSharp] = useState<{ dataUrl: string; preview: Preview; diagnostics?: IconRenderResult["diagnostics"] } | null>(null);
  const [raster, setRaster] = useState<RasterMeasurement | null>(null);
  const [sharpeningStop, setSharpeningStop] = useState<{ preview: Preview; error: string | null } | null>(null);
  const [sharpening, setSharpening] = useState<{ completed: number; total: number } | null>(null);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const iconShotLabel = useLabel("ui.host.iconShot");
  const renderingLabel = useLabel("ui.host.rendering");
  const failedLabel = useLabel("ui.host.iconRenderFailed");
  const cancelLabel = useLabel("ui.common.cancel");
  const cancelledLabel = useLabel("ui.host.iconRenderCancelled");
  const approximationLabel = useLabel("ui.host.iconRenderApproximation");
  const nativeBoreFallbackLabel = useLabel("ui.host.iconRenderNativeBoreFallback");
  const textureMaskApproximationLabel = useLabel("ui.host.iconRenderTextureMaskApproximation");
  const retryLabel = useLabel("ui.common.retry");
  useEffect(() => {
    setError(null);
    setProgress(null);
    setCancelled(false);
    if (!prepared) {
      setPreview(null);
      setSharp(null);
      setRaster(null);
      setSharpeningStop(null);
      return;
    }
    const controller = new AbortController();
    rendering.current = controller;
    const frame = requestAnimationFrame(() => {
      if (controller.signal.aborted) return;
      void prepared.render(controller.signal, (completed, total) => {
        if (!controller.signal.aborted) setProgress({ completed, total });
      }, { rasterPreview: true })
        .then((result) => {
          if (controller.signal.aborted) return;
          setPreview({ revision: ++previewRevision.current, dataUrl: result.dataUrl, request: prepared.request, surfaceId: node.surfaceId, diagnostics: result.diagnostics });
          setSharp(null);
          setSharpeningStop(null);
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
  }, [prepared, node.surfaceId, attempt]);
  const host = useRef<HTMLDivElement | null>(null);
  const shown = preview?.surfaceId === node.surfaceId ? preview : null;
  const current = shown?.request === request ? shown : null;
  const stopped = sharpeningStop?.preview === current ? sharpeningStop : null;
  const sharpened = sharp?.preview === current && current !== null;
  const coarse = raster !== null && raster.src === current?.dataUrl && raster.coarse;
  const showingSharpPreview = sharp?.preview === shown;
  const visibleSrc = showingSharpPreview ? sharp.dataUrl : shown?.dataUrl;
  const visibleRasterReady = raster?.src === visibleSrc && raster?.ready === true;
  const decodeFailed = current !== null && decodeFailure?.preview === current && decodeFailure.src === visibleSrc;
  const finished = current && !decodeFailed && (current.request.format !== "png" || (visibleRasterReady && (sharpened || !coarse || stopped))) ? (sharpened ? sharp!.dataUrl : current.dataUrl) : null;
  useEffect(() => {
    const instance = host.current?.closest<HTMLElement>("[data-surface-session-instance-id]")?.dataset.surfaceSessionInstanceId;
    return request && instance && error === null && !cancelled && !decodeFailed ? offerDrawnPictureV1(instance, node.surfaceId, finished) : undefined;
  }, [request, node.surfaceId, finished, error, cancelled, decodeFailed]);
  useEffect(() => {
    if (!prepared || !current || !coarse || sharpened || stopped || decodeFailed) return;
    const controller = new AbortController();
    sharpeningController.current = controller;
    setSharpening({ completed: 0, total: 1 });
    void prepared.render(controller.signal, (completed, total) => {
      if (!controller.signal.aborted) setSharpening({ completed, total });
    })
      .then((result) => {
        if (!controller.signal.aborted) setSharp({ dataUrl: result.dataUrl, preview: current, diagnostics: result.diagnostics });
      })
      .catch((renderError: unknown) => {
        if (!controller.signal.aborted) setSharpeningStop({ preview: current, error: renderError instanceof Error ? renderError.message : String(renderError) });
      })
      .finally(() => {
        if (sharpeningController.current !== controller) return;
        sharpeningController.current = null;
        setSharpening(null);
      });
    return () => {
      controller.abort();
      if (sharpeningController.current === controller) sharpeningController.current = null;
      setSharpening(null);
    };
  }, [prepared, current, coarse, sharpened, stopped, decodeFailed]);
  if (sceneRequest === "invalid") {
    return <HostActivity error message={failedLabel} />;
  }
  if (!scene || !request) {
    return <div className="flex h-full items-center justify-center text-sm opacity-60">{emptySceneLabel}</div>;
  }
  const drawn = shown?.request ?? request;
  const color = opaqueSheetColor(drawn.background, drawn.drawing?.background !== false);
  const retry = { label: retryLabel, run: () => {
    if (decodeFailed) { setDecodeFailure(null); setPreview(null); setSharp(null); setAttempt(previous => previous + 1); }
    else if (stopped) setSharpeningStop(null);
    else setAttempt(previous => previous + 1);
  } };
  const cancel = { label: cancelLabel, run: () => {
    if (current && sharpeningController.current) {
      sharpeningController.current.abort();
      setSharpeningStop({ preview: current, error: null });
    } else if (current && sharpened && !visibleRasterReady) {
      setSharp(null);
      setSharpeningStop({ preview: current, error: null });
    } else {
      rendering.current?.abort();
      if (current && !visibleRasterReady) {
        setPreview(null);
        setRaster(null);
      }
      setCancelled(true);
    }
  } };
  const progressed = (current ? sharpening : null) ?? progress;
  const failure = error ?? stopped?.error ?? null;
  const diagnostics = sharp?.preview === current ? sharp.diagnostics : current?.diagnostics;
  const notices = [
    diagnostics?.some(({ code }) => code === "source-mesh-approximation") && approximationLabel,
    diagnostics?.some(({ code }) => code === "native-bore-fallback") && nativeBoreFallbackLabel,
    diagnostics?.some(({ code }) => code === "texture-mask-approximation") && textureMaskApproximationLabel,
  ].filter(Boolean).join(" ");
  const status = decodeFailed ? (
    <HostActivity error message={failedLabel} action={retry} />
  ) : failure !== null ? (
    <HostActivity error message={failedLabel} detail={failure} action={retry} />
  ) : cancelled || stopped ? (
    <HostActivity message={cancelledLabel} action={retry} />
  ) : current && !sharpening && (current.request.format !== "png" || visibleRasterReady) ? (notices ? <HostActivity message={notices} /> : null) : (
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
                key={`${shown.revision}:${showingSharpPreview}`}
                alt={scene.footer ?? iconShotLabel}
                src={visibleSrc!}
                onDecodeError={(src) => setDecodeFailure({ preview: shown, src })}
                placement={placement}
                settledWidth={settledWidth}
                settledHeight={settledHeight}
                shotWidth={drawn.format === "png" ? drawn.width : 0}
                onCoarse={setRaster}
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
function SheetImage({ alt, src, placement, settledWidth, settledHeight, shotWidth, onCoarse, onDecodeError }: Readonly<{ alt: string; src: string; placement?: { width: number; height: number }; settledWidth?: number; settledHeight?: number; shotWidth: number; onCoarse: (measurement: RasterMeasurement) => void; onDecodeError: (src: string) => void }>) {
  const [loaded, setLoaded] = useState<{ src: string; width: number } | null>(null);
  const width = loaded?.src === src ? loaded.width : 0;
  const coarse = rasterTooCoarse(width, shotWidth, settledWidth ?? 0, window.devicePixelRatio);
  const ready = shotWidth === 0 || (width > 0 && (settledWidth ?? 0) > 0);
  useEffect(() => onCoarse({ src, coarse, ready }), [src, coarse, ready, onCoarse]);
  const scaled = placement && settledWidth && settledHeight && (placement.width !== settledWidth || placement.height !== settledHeight);
  return (
    <img
      alt={alt}
      src={src}
      draggable={false}
      className="block h-full w-full max-w-none object-contain"
      style={scaled ? { width: settledWidth, height: settledHeight, transformOrigin: "0 0", transform: `scale(${placement.width / settledWidth}, ${placement.height / settledHeight})`, willChange: "transform" } : undefined}
      onLoad={(event) => setLoaded({ src, width: event.currentTarget.naturalWidth })}
      onError={() => onDecodeError(src)}
    />
  );
}
//#endregion IconRenderHost
//#endregion 🔖️IconRenderHost
