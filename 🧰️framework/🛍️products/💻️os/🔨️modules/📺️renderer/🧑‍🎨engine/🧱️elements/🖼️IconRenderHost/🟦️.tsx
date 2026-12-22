// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/IconRenderHost/component.tsx
/** 🖼️ `IconRenderHost` — renders an icon-render scene: offscreen GLB shot preview inside a shot
 * frame, see https://threejs.org/docs/#examples/en/renderers/SVGRenderer. */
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
  const rendering = useRef<AbortController | null>(null);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const iconShotLabel = useLabel("ui.host.iconShot");
  const renderingLabel = useLabel("ui.host.rendering");
  const failedLabel = useLabel("ui.host.iconRenderFailed");
  const cancelLabel = useLabel("ui.common.cancel");
  const cancelledLabel = useLabel("ui.host.iconRenderCancelled");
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
      })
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
  }, [request, node.surfaceId]);
  if (!scene || !request) {
    return <div className="flex h-full items-center justify-center text-sm opacity-60">{emptySceneLabel}</div>;
  }
  const shown = preview?.surfaceId === node.surfaceId ? preview : null;
  const drawn = shown?.request ?? request;
  const frameBackground = drawn.format === "svg" && (shown !== null || drawn.drawing?.background === false) ? "transparent" : drawn.background;
  const pending = cancelled ? (
    <div role="status" className="text-sm opacity-60">{cancelledLabel}</div>
  ) : shown?.request === request ? null : (
    <div className="flex flex-col items-center justify-center gap-2 text-sm">
      <span role="status">{renderingLabel}</span>
      <progress aria-label={renderingLabel} className="w-full max-w-24" value={progress?.completed} max={progress?.total} />
      <button type="button" className="rounded border px-2 py-1" onClick={() => {
        rendering.current?.abort();
        setCancelled(true);
      }}>{cancelLabel}</button>
    </div>
  );
  const content = error ? (
    <div className="flex h-full flex-col items-center justify-center p-4 text-center text-sm text-destructive"><span>{failedLabel}</span><span>{error}</span></div>
  ) : shown ? (
    <div className="relative h-full w-full">
      <img alt={scene.footer ?? iconShotLabel} className="block h-full w-full object-contain" src={shown.dataUrl} />
      {pending ? <div className="absolute inset-x-0 bottom-0 flex justify-center bg-background/80 p-1">{pending}</div> : null}
    </div>
  ) : (
    <div className="flex h-full items-center justify-center">{pending}</div>
  );
  return (
    <div className="semio-icon-render-host absolute inset-0 flex flex-col" data-surface-id={node.surfaceId}>
      <div className="relative min-h-0 flex-1">
        <IconShotFrame background={frameBackground} height={request.height} shape={request.shape ?? "rectangle"} width={request.width}>
          {content}
        </IconShotFrame>
      </div>
      {scene.footer ? <div className="shrink-0 px-3 pb-2 text-center text-xs opacity-60">{scene.footer}</div> : null}
    </div>
  );
}
//#endregion IconRenderHost
//#endregion 🔖️IconRenderHost
