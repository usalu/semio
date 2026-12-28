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
  if (!scene || !request) {
    return <div className="flex h-full items-center justify-center text-sm opacity-60">{emptySceneLabel}</div>;
  }
  const shown = preview?.surfaceId === node.surfaceId ? preview : null;
  const drawn = shown?.request ?? request;
  const frameBackground = shown !== null || drawn.drawing?.background === false ? "transparent" : drawn.background;
  const retry = { label: retryLabel, run: () => setAttempt(previous => previous + 1) };
  const cancel = { label: cancelLabel, run: () => {
    rendering.current?.abort();
    setCancelled(true);
  } };
  const status = error !== null ? (
    <HostActivity error message={failedLabel} detail={error} action={retry} />
  ) : cancelled ? (
    <HostActivity message={cancelledLabel} action={retry} />
  ) : shown?.request === request ? null : (
    <HostActivity message={renderingLabel} progress={{ label: renderingLabel, value: progress?.completed, max: progress?.total }} action={cancel} />
  );
  const content = shown ? (
    <div className="relative h-full w-full">
      <img alt={scene.footer ?? iconShotLabel} className="block h-full w-full object-contain" src={shown.dataUrl} />
      {status ? <div className="absolute inset-x-0 bottom-0 flex max-h-full bg-background/80">{status}</div> : null}
    </div>
  ) : (
    <div className="flex h-full min-w-0 items-center">{status}</div>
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
