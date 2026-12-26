/** 🎞️ TiledMapHost render effects: the layout effect that creates the renderer and session, the scene-sync effects that feed the renderer, the popup placement effect and the wheel zoom handler. */
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { useCanvasAppearanceSync } from "@semio-tech/ui-react";
import { createMapSession } from "../../🪪️WasmSessionLoader/🟦️.tsx";
import { DEFAULT_CAMERA_JSON, type MapCamera, type MapRenderMode, parseCameraJson, parseMapFraming, parseMapScreenPoint } from "../📐️map-parsing/🟦️.ts";
import { EMPTY_MAP_TILE_STATUS, MapRenderer } from "../🖼️map-renderer/🟦️.ts";
import { mapWheelTravelPx } from "../🎡️map-wheel/🟦️.ts";
import type { MapCore1 } from "../🧰️map-state/🟦️.ts";

type MapRendererFailure = "session" | "canvas2d" | "scene" | "tile-refresh" | "recovery" | "startup-timeout";

const MAP_STARTUP_TIMEOUT_MS = 15_000;
const MAP_GPU_ATTACH_TIMEOUT_MS = 4_000;
const KEYBOARD_PAN = new Map<string, readonly [number, number]>([
  ["ArrowRight", [-64, 0]], ["ArrowLeft", [64, 0]], ["ArrowDown", [0, -64]], ["ArrowUp", [0, 64]],
]);
const KEYBOARD_ZOOM = new Map([["+", -120], ["=", -120], ["-", 120]]);

// #region TiledMapHost
/** 🎞️ Creates the renderer, keeps it in step with the scene lanes and installs the wheel zoom. */
export function useMapRenderEffects(core: MapCore1) {
  const { applyKeptViewRef, canvasRef, clampCamera, containerRef, dispatchCameraRef, frameListenersRef, mirrorSessionCameraToReact, mirrorSessionCameraToReactRef, panningRef, popupFeature, popupRef, readContainerSize, rememberView, rendererRef, scene, setContextMenu, setMarqueeOverlay, setTileStatus, shellScope, userAdjustedCameraRef } = core;
  const [renderAttempt, setRenderAttempt] = useState(0);
  const [canvasRevision, setCanvasRevision] = useState(0);
  const [rendererFailure, setRendererFailure] = useState<MapRendererFailure | null>(null);
  const rendererUnavailable = rendererFailure !== null;
  const recoveryCamera = useRef<MapCamera | null>(null);
  const pendingCanvas = useRef<((canvas: HTMLCanvasElement | null) => void) | null>(null);
  const placePopup = useRef<(() => void) | null>(null);
  const latestScene = useRef(scene);
  latestScene.current = scene;
  const shownCameraJson = useRef(scene?.cameraJson);
  applyKeptViewRef.current = (kept) => {
    const renderer = rendererRef.current;
    const camera = renderer ? clampCamera(kept) : kept;
    userAdjustedCameraRef.current = true;
    if (renderer) {
      renderer.applyCameraToSession(camera);
      renderer.scheduleRefreshTiles();
    } else recoveryCamera.current = camera;
    dispatchCameraRef.current(camera);
  };
  const retryRenderer = useCallback(() => {
    setRendererFailure(null);
    setCanvasRevision((revision) => revision + 1);
    setRenderAttempt((attempt) => attempt + 1);
  }, []);

  useLayoutEffect(() => {
    pendingCanvas.current?.(canvasRef.current);
    pendingCanvas.current = null;
  }, [canvasRef, canvasRevision]);

  useLayoutEffect(() => {
    const initialCanvas = canvasRef.current;
    const container = containerRef.current;
    if (!initialCanvas || !container || !scene) return;
    let canvas = initialCanvas;
    setRendererFailure(null);
    let disposed = false;
    let renderer: MapRenderer | null = null;
    let resizeRafId: number | null = null;
    let resizeObserver: ResizeObserver | null = null;
    let attachTimer: ReturnType<typeof setTimeout> | undefined;
    let usingCanvas2d = false;
    let stopWatchingContext = () => {};
    const dpr = globalThis.devicePixelRatio || 1;
    const release = (): void => {
      if (disposed) return;
      disposed = true;
      clearTimeout(startupTimer);
      clearTimeout(attachTimer);
      pendingCanvas.current?.(null);
      pendingCanvas.current = null;
      stopWatchingContext();
      resizeObserver?.disconnect();
      if (resizeRafId !== null && typeof globalThis.cancelAnimationFrame === "function") globalThis.cancelAnimationFrame(resizeRafId);
      if (rendererRef.current === renderer) rendererRef.current = null;
      renderer?.dispose();
      setTileStatus(EMPTY_MAP_TILE_STATUS);
    };
    const fail = (failure: MapRendererFailure): void => {
      if (disposed) return;
      if (renderer && rendererRef.current === renderer) {
        recoveryCamera.current = renderer.camera;
        try {
          recoveryCamera.current = renderer.readCameraFromSession() ?? recoveryCamera.current;
        } catch {}
      }
      release();
      panningRef.current = false;
      setMarqueeOverlay(null);
      setContextMenu((previous) => ({ ...previous, open: false }));
      setRendererFailure(failure);
    };
    const startupTimer = setTimeout(() => fail("startup-timeout"), MAP_STARTUP_TIMEOUT_MS);
    const attachCanvas2d = async (next: MapRenderer): Promise<void> => {
      if (disposed) return;
      stopWatchingContext();
      const wasFocused = canvas.ownerDocument.activeElement === canvas;
      const replacement = await new Promise<HTMLCanvasElement | null>((resolve) => {
        pendingCanvas.current = resolve;
        setCanvasRevision((revision) => revision + 1);
      });
      if (!replacement || disposed) return;
      canvas = replacement;
      const { w, h } = readContainerSize();
      await next.attach(replacement, w, h, globalThis.devicePixelRatio || 1, true);
      usingCanvas2d = true;
      if (wasFocused && replacement.ownerDocument.activeElement === replacement.ownerDocument.body) {
        replacement.focus({ preventScroll: true });
      }
    };
    const recover = (): void => {
      const next = renderer;
      if (disposed || !next) return;
      if (usingCanvas2d) {
        fail("recovery");
        return;
      }
      next.stopLoop();
      void attachCanvas2d(next).then(() => {
        if (disposed) return;
        watchContext();
        next.startLoop(recover);
        next.scheduleRefreshTiles();
      }).catch(() => fail("recovery"));
    };
    const watchContext = (): void => {
      const watched = canvas;
      watched.addEventListener("contextlost", recover);
      stopWatchingContext = () => watched.removeEventListener("contextlost", recover);
    };

    let bootFailure: MapRendererFailure = "session";
    const boot = async (): Promise<void> => {
      const session = await createMapSession();
      if (disposed) {
        session.free();
        return;
      }
      bootFailure = "scene";
      const next = new MapRenderer(scene.tileUrlTemplate, scene.vectorTileUrlTemplate, session);
      renderer = next;
      next.onTileStatus = setTileStatus;
      next.onFrame = () => {
        placePopup.current?.();
        for (const listener of frameListenersRef.current) listener();
      };
      let { w, h } = readContainerSize();
      for (let attempt = 0; attempt < 240 && (w < 64 || h < 64); attempt += 1) {
        await new Promise<void>((resolve) => {
          if (typeof globalThis.requestAnimationFrame === "function") globalThis.requestAnimationFrame(() => resolve());
          else queueMicrotask(resolve);
        });
        if (disposed) return;
        ({ w, h } = readContainerSize());
      }
      try {
        await Promise.race([
          next.attach(initialCanvas, w, h, dpr),
          new Promise<never>((_, reject) => {
            attachTimer = setTimeout(() => reject(new Error("WebGPU canvas attachment timed out")), MAP_GPU_ATTACH_TIMEOUT_MS);
          }),
        ]);
        usingCanvas2d = canvas.dataset.mapRenderer === "canvas2d";
      } catch {
        bootFailure = "canvas2d";
        await attachCanvas2d(next);
      } finally {
        clearTimeout(attachTimer);
      }
      if (disposed) return;
      bootFailure = "scene";
      watchContext();
      const current = latestScene.current ?? scene;
      next.setRenderMode(current.renderMode as MapRenderMode);
      next.setVectorStyle(current.vectorStyle);
      next.setLayerVisibilityJson(current.layerVisibilityJson);
      next.setLayerStrokeScaleJson(current.layerStrokeScaleJson);
      next.syncDescriptor(current.mapDescriptorJson);
      next.syncInteraction(current.selectionJson, current.hoverJson);
      next.syncTheme();
      rendererRef.current = next;

      const providedCamera = parseCameraJson(current.cameraJson);
      const framing = parseMapFraming(current.cameraJson);
      if (recoveryCamera.current) {
        next.applyCameraToSession(clampCamera(recoveryCamera.current));
        recoveryCamera.current = null;
      } else if (framing) {
        const framed = next.frameCameraInSession(framing);
        if (framed) {
          userAdjustedCameraRef.current = true;
          dispatchCameraRef.current(framed);
        }
      } else if (!userAdjustedCameraRef.current) {
        if (current.cameraJson === DEFAULT_CAMERA_JSON) session.fitWorldCamera();
        else if (providedCamera) next.applyCameraToSession(clampCamera(providedCamera));
        const bootCamera = next.readCameraFromSession();
        if (bootCamera) {
          next.applyCameraToSession(bootCamera);
          const sameCamera = providedCamera != null && Math.abs(bootCamera.x - providedCamera.x) < 1e-6 && Math.abs(bootCamera.y - providedCamera.y) < 1e-6 && Math.abs(bootCamera.zoom - providedCamera.zoom) < 1e-6;
          if (!sameCamera) dispatchCameraRef.current(bootCamera);
        }
      }

      const applySize = (): void => {
        const nextDpr = globalThis.devicePixelRatio || 1;
        const { w, h } = readContainerSize();
        const before = next.session.cameraJson();
        if (!next.setSize(w, h, nextDpr)) return;
        if (next.session.cameraJson() === before) next.invalidate();
        else mirrorSessionCameraToReactRef.current();
        next.scheduleRefreshTiles();
      };

      resizeObserver =
        typeof ResizeObserver === "undefined"
          ? null
          : new ResizeObserver(() => {
              if (resizeRafId !== null) return;
              const schedule =
                typeof globalThis.requestAnimationFrame === "function"
                  ? (fn: () => void) => {
                      resizeRafId = globalThis.requestAnimationFrame(() => {
                        resizeRafId = null;
                        fn();
                      });
                    }
                  : (fn: () => void) => {
                      queueMicrotask(fn);
                    };
              schedule(() => {
                if (disposed) return;
                applySize();
              });
            });
      resizeObserver?.observe(container);

      applySize();
      next.startLoop(recover);
      next.setLodMode(current.lodMode);
      void next.refreshTiles().catch(() => fail("tile-refresh"));
      clearTimeout(startupTimer);
    };
    void boot().catch(() => fail(bootFailure));
    return release;
  }, [clampCamera, readContainerSize, renderAttempt, scene?.tileUrlTemplate, scene?.vectorTileUrlTemplate]);

  useCanvasAppearanceSync(() => rendererRef.current?.syncTheme(), true, shellScope?.rootRef.current ?? undefined);

  useEffect(() => {
    if (!scene) return;
    const renderer = rendererRef.current;
    if (!renderer) return;
    renderer.setRenderMode(scene.renderMode as MapRenderMode);
    renderer.scheduleRefreshTiles();
  }, [scene?.renderMode]);

  useEffect(() => {
    if (!scene) return;
    rendererRef.current?.setVectorStyle(scene.vectorStyle);
  }, [scene?.vectorStyle]);

  useEffect(() => {
    if (!scene) return;
    rendererRef.current?.setLodMode(scene.lodMode);
  }, [scene?.lodMode]);

  useEffect(() => {
    if (!scene) return;
    rendererRef.current?.setLayerVisibilityJson(scene.layerVisibilityJson);
  }, [scene?.layerVisibilityJson]);

  useEffect(() => {
    if (!scene) return;
    rendererRef.current?.setLayerStrokeScaleJson(scene.layerStrokeScaleJson);
  }, [scene?.layerStrokeScaleJson]);

  useEffect(() => {
    if (!scene) return;
    rendererRef.current?.syncDescriptor(scene.mapDescriptorJson);
    rendererRef.current?.scheduleRefreshTiles();
  }, [scene?.mapDescriptorJson]);

  useEffect(() => {
    if (!scene || !rendererRef.current) return;
    rendererRef.current.syncInteraction(scene.selectionJson, scene.hoverJson);
  }, [scene?.selectionJson, scene?.hoverJson]);

  useEffect(() => {
    if (!scene || panningRef.current) return;
    const renderer = rendererRef.current;
    const shown = shownCameraJson.current;
    shownCameraJson.current = scene.cameraJson;
    const framing = parseMapFraming(scene.cameraJson);
    if (framing) {
      const framed = renderer?.frameCameraInSession(framing);
      if (framed) {
        userAdjustedCameraRef.current = true;
        dispatchCameraRef.current(framed);
      }
    } else {
      const camera = parseCameraJson(scene.cameraJson);
      if (!camera) return;
      renderer?.applyCameraToSession(clampCamera(camera));
      if (shown !== undefined && shown !== scene.cameraJson) rememberView(camera, userAdjustedCameraRef.current);
    }
    renderer?.scheduleRefreshTiles();
  }, [clampCamera, scene?.cameraJson]);

  useEffect(() => {
    const recover = (): void => {
      if (document.visibilityState !== "hidden") rendererRef.current?.recoverTiles();
    };
    window.addEventListener("online", recover);
    document.addEventListener("visibilitychange", recover);
    return () => {
      window.removeEventListener("online", recover);
      document.removeEventListener("visibilitychange", recover);
    };
  }, [rendererRef]);

  const retryTiles = useCallback(() => rendererRef.current?.retryTiles(), [rendererRef]);

  useEffect(() => {
    if (!popupFeature || rendererUnavailable) return undefined;
    let placed = "";
    const place = () => {
      const session = rendererRef.current?.session;
      const popup = popupRef.current;
      const view = session && popup ? `${session.cameraJson()}|${canvasRef.current?.width}x${canvasRef.current?.height}` : "";
      if (session && popup && view !== placed) {
        const parsed = parseMapScreenPoint(session.featureScreenJson(popupFeature.kind, popupFeature.id));
        if (parsed) {
          popup.style.left = `${parsed.x}px`;
          popup.style.top = `${parsed.y}px`;
          placed = view;
        }
      }
    };
    placePopup.current = place;
    place();
    return () => {
      placePopup.current = null;
    };
  }, [popupFeature, rendererUnavailable, scene?.mapDescriptorJson]);

  const applyWheelZoom = useCallback(
    (event: WheelEvent): void => {
      event.preventDefault();
      event.stopPropagation();
      const r = rendererRef.current;
      const canvas = canvasRef.current;
      if (!r || !canvas) return;
      const rect = canvas.getBoundingClientRect();
      const deltaY = mapWheelTravelPx(event);
      userAdjustedCameraRef.current = true;
      r.session.wheelScreen(event.clientX - rect.left, event.clientY - rect.top, deltaY);
      mirrorSessionCameraToReact();
      r.scheduleRefreshTiles();
    },
    [mirrorSessionCameraToReact],
  );

  useEffect(() => {
    const element = containerRef.current;
    if (!element) return undefined;
    element.addEventListener("wheel", applyWheelZoom, { passive: false });
    return () => element.removeEventListener("wheel", applyWheelZoom);
  }, [applyWheelZoom]);

  const onMapKeyDown = useCallback((event: Pick<KeyboardEvent, "key" | "altKey" | "ctrlKey" | "metaKey" | "preventDefault" | "stopPropagation">): void => {
    if (event.altKey || event.ctrlKey || event.metaKey || panningRef.current) return;
    const renderer = rendererRef.current;
    const canvas = canvasRef.current;
    if (!renderer?.session.rendererReady() || !canvas) return;
    const offset = KEYBOARD_PAN.get(event.key);
    const zoomDelta = KEYBOARD_ZOOM.get(event.key);
    if (!offset && zoomDelta === undefined) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = canvas.getBoundingClientRect();
    const x = rect.width / 2;
    const y = rect.height / 2;
    userAdjustedCameraRef.current = true;
    if (offset) {
      renderer.session.pointerDownScreen(x, y, 1);
      renderer.session.pointerMoveScreen(x + offset[0], y + offset[1]);
      renderer.session.pointerUpScreen(x + offset[0], y + offset[1]);
    } else if (zoomDelta !== undefined) {
      renderer.session.wheelScreen(x, y, zoomDelta);
    }
    mirrorSessionCameraToReact();
    renderer.scheduleRefreshTiles();
  }, [canvasRef, mirrorSessionCameraToReact, panningRef, rendererRef, userAdjustedCameraRef]);
  return { onMapKeyDown, renderAttempt: canvasRevision, rendererFailure, rendererUnavailable, retryRenderer, retryTiles };
}

export type MapCore2 = MapCore1 & ReturnType<typeof useMapRenderEffects>;
// #endregion TiledMapHost
