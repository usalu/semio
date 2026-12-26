// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/IconRenderHost/component.tsx
/** 🖼️ `IconRenderHost` — renders an icon-render scene: offscreen GLB shot preview inside a shot
 * frame, see https://developer.mozilla.org/en-US/docs/Web/SVG. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { IconShotFrame, useLabel, type IconRenderRequest } from "@semio-tech/ui-react";
import { renderIconRequest } from "./🚚️request/🟦️.ts";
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
  if (!scene || !request) {
    return <div className="flex h-full items-center justify-center text-sm opacity-60">{emptySceneLabel}</div>;
  }
  const shown = preview?.surfaceId === node.surfaceId ? preview : null;
  const drawn = shown?.request ?? request;
  const frameBackground = shown !== null || drawn.drawing?.background === false ? "transparent" : drawn.background;
  const buttonClass = "pointer-events-auto rounded border px-2 py-1";
  const retry = <button type="button" className={buttonClass} onClick={() => setAttempt((previous) => previous + 1)}>{retryLabel}</button>;
  const pending = cancelled ? (
    <div className="flex flex-col items-center gap-2 text-sm"><span role="status">{cancelledLabel}</span>{retry}</div>
  ) : shown?.request === request ? null : (
    <div className="flex flex-col items-center justify-center gap-2 text-sm">
      <span role="status">{renderingLabel}</span>
      <progress aria-label={renderingLabel} className="w-full max-w-24" value={progress?.completed} max={progress?.total} />
      <button type="button" className={buttonClass} onClick={() => {
        rendering.current?.abort();
        setCancelled(true);
      }}>{cancelLabel}</button>
    </div>
  );
  const status = error ? (
    <div className="flex flex-col items-center gap-2 p-2 text-center text-sm">
      <div role="alert" className="flex flex-col text-destructive"><span>{failedLabel}</span><span>{error}</span></div>
      {retry}
    </div>
  ) : pending;
  const content = shown ? (
    <div className="relative h-full w-full">
      <img alt={scene.footer ?? iconShotLabel} className="block h-full w-full object-contain" src={shown.dataUrl} />
      {status ? <div className="absolute inset-x-0 bottom-0 flex justify-center bg-background/80 p-1">{status}</div> : null}
    </div>
  ) : (
    <div className="flex h-full items-center justify-center">{status}</div>
  );
  return (
    <div className="semio-icon-render-host absolute inset-0 flex flex-col" data-surface-id={node.surfaceId}>
      <div className="relative min-h-0 flex-1">
        <IconShotFrame background={frameBackground} height={drawn.height} shape={drawn.shape ?? "rectangle"} width={drawn.width}>
          {content}
        </IconShotFrame>
      </div>
      {scene.footer ? <div className="shrink-0 px-3 pb-2 text-center text-xs opacity-60">{scene.footer}</div> : null}
    </div>
  );
}
//#endregion IconRenderHost
//#endregion 🔖️IconRenderHost
