import { Surface } from "@semio-tech/ui-react";
// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/Paint2dHost/component.tsx
/** 🖌️ `Paint2dHost` — raster-2d `ComponentSceneHost`: drives a `paint2d`-shaped scene through
 * the raster wasm session (brush/selection utilities, marquee selection, navigator viewport), reusing
 * `Canvas2dHost`'s pan/zoom camera math and `Interpreter`'s surface context-menu plumbing. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { paint2dFrameV1, paint2dNeedsFitV1, type Paint2dFrameV1 } from "./🖼️canvas-fit/🟦️.ts";
import { Paint2dPendingImports } from "./🫥️pending-import/🟦️.tsx";
import { useCallback, useContext, useEffect, useEffectEvent, useMemo, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent, type PointerEvent as ReactPointerEvent, type WheelEvent as ReactWheelEvent } from "../⚛️react-port/🟦️.ts";
import {
  ContextMenuController,
  registerIntroductionSurfaceResolver,
  windowElementId,
  useLabel,
  useTranslation,
  useShellScopeOptional,
  useCanvasAppearanceSync,
  useCanvasPickInteraction,
  marqueeModeFromModifiers,
  selectionMergeIds,
  marqueeCoverageFromGesture,
  screenRectFromPoints,
  type SelectionMarqueeCoverage,
  type SelectionMarqueeMethod,
  SelectionMarquee,
  CanvasPickMenu,
  type ContextMenuItem, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { syncSessionCanvasTheme } from "@semio-tech/ui-styling";
import { createDemandFrameScheduler, frameDemandingSessionV1 } from "@semio-tech/framework/canvas/react-renderer";
import { GestureRecognizer, type ComponentSceneHostProps, type Paint2dScene, type ActionDispatchLifecycleV1, type MergeMode, type UiComponentSceneNode, type PluginContextMenuRequest, type ContextMenuItemSpec } from "@semio-tech/framework";
import { type RasterWasmSession, createRasterSession } from "../🪪️WasmSessionLoader/🟦️.tsx";
import { Paint2dImageLedger, paint2dAssetAwaited, paint2dImageSlots, parsePaint2dAssets, retainPaint2dAssetCacheV1, type Paint2dAssetRecord } from "./🖼️images/🟦️.ts";
import { Paint2dImagePlaceholders } from "./⏳️image-loading/🟦️.tsx";
import { pixelLayers } from "./✍️editing/🟦️.ts";
import { PixelEditingOverlay } from "./✍️editing/🟦️.tsx";
import { ContentEditingOverlay } from "./✍️editing/🔤️content/🟦️.tsx";
import { contentTools } from "./✍️editing/🔤️content/🟦️.ts";
import { TransformOverlay, useTransformPreview } from "./✍️editing/🔄️transform/🟦️.tsx";
import { ZoomOverlay } from "./✍️editing/🔍️zoom/🟦️.tsx";
import { isTransformTool } from "./✍️editing/🔄️transform/🟦️.ts";
import { keyboardCameraStep } from "./✍️editing/⌨️keyboard/🟦️.ts";
import { useViewSnap, ViewAidsOverlay } from "./📏️view-aids/🟦️.tsx";
// 🐢️ Direct element-to-element imports — `Canvas2dHost`/`🟦️Interpreter` already landed in a prior batch.
import { type CanvasCamera, canvasPinchCamera, screenToWorldLogical, worldToScreenLogical, wheelCameraAtScreen, observedCameraRefV1 } from "../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { resizeCanvasBackingStore } from "../📐️Canvas2dHost/📏️backing-store/🟦️.ts";
import { canvasSpaceHeldV1, trackCanvasSpaceV1 } from "../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import { world3dHoverActionArgs, world3dSelectionActionArgs } from "../🌐️World3dHost/🖱️interaction-domain-args/🟦️.ts";
import { useMapContextMenuSpecs, useShellContextMenuFallback, openSurfaceContextMenu, type SurfaceContextMenuResult } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { WindowActiveUtilityContext, WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { TransientNoticePortContext } from "../🏛️ShellHost/🍞️transient-notice/📣️port/🟦️.ts";
import { heldEventCopyV1 } from "../🚦️input-order/🟦️.ts";
import { createHeldPressV1 } from "./🚦️held-press/🟦️.ts";

/** ⏳️ How much of one frame the retained compositing may use before it yields to input and paint. */
const PAINT2D_RENDER_BUDGET_MILLISECONDS = 8;

/** 🕹️ Raster's framework-owned layer interaction domain and its one granularity (`✏️editor/🦀️.rs`
 * `.interaction(InteractionDefinition { id: "layers", granularities: [layer] })`). */
const PAINT2D_INTERACTION_DOMAIN = "layers";
const PAINT2D_LAYER_GRANULARITY = "layer";
// #endregion 🔌️Adapters

//#region 🔖️Paint2dHost
//#region Paint2dParsing
const PAINT_2D_MARQUEE_THRESHOLD_PX = 4;

type Paint2dViewportSize = { readonly width: number; readonly height: number };
type Paint2dScreenRect = { readonly x: number; readonly y: number; readonly width: number; readonly height: number };
type Paint2dPickTarget = { readonly domain: string; readonly id: string; readonly generality: number };

function parsePaint2dCameraJson(json: string | undefined): CanvasCamera {
  try {
    const parsed = JSON.parse(json ?? "{}") as Partial<CanvasCamera>;
    return { x: Number(parsed.x ?? 0), y: Number(parsed.y ?? 0), zoom: Number(parsed.zoom ?? 1) };
  } catch {
    return { x: 0, y: 0, zoom: 1 };
  }
}

function paint2dCameraEqual(a: CanvasCamera, b: CanvasCamera): boolean {
  return a.x === b.x && a.y === b.y && a.zoom === b.zoom;
}

function parsePaint2dViewport(json: string | undefined): Paint2dViewportSize | null {
  if (!json) return null;
  try {
    const parsed = JSON.parse(json) as Partial<Paint2dViewportSize>;
    if (parsed.width == null || parsed.height == null) return null;
    return { width: Number(parsed.width), height: Number(parsed.height) };
  } catch {
    return null;
  }
}

function parsePaint2dSelection(json: string | undefined): string[] {
  try {
    const parsed = JSON.parse(json ?? "[]") as unknown;
    return Array.isArray(parsed) ? parsed.filter((value): value is string => typeof value === "string") : [];
  } catch {
    return [];
  }
}

export function base64ToBytes(base64: string): Uint8Array {
  const native = (Uint8Array as { fromBase64?: (text: string) => Uint8Array }).fromBase64;
  if (native) return native(base64);
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes;
}
//#endregion Paint2dParsing

//#region Paint2dPaintWitness
/** 📐️ What one scene asset would hand the compositor, without the pixels: how it is encoded, the extent its record declares
 * (`null` when it declares none) and whether the picture is here. Nothing is read from the payload. */
export type Paint2dAssetExtent = { readonly mime: string | null; readonly width: number | null; readonly height: number | null; readonly loaded: boolean };

export function paint2dAssetExtent(asset: Partial<Paint2dAssetRecord> | null | undefined): Paint2dAssetExtent {
  const size = (value: unknown): number | null => (typeof value === "number" && Number.isSafeInteger(value) && value > 0 ? value : null);
  return { mime: typeof asset?.mime === "string" ? asset.mime : null, width: size(asset?.width), height: size(asset?.height), loaded: typeof asset?.data === "string" };
}

/** 🔬️ The paint witness a raster surface publishes on its own element, the `paint-2d` twin of
 * `World3dHost`'s `data-meshes-json`/`data-instances-json`: `layersJson` is the layer forest the
 * compositor draws, `assetsJson` maps every image key to its {@link Paint2dAssetExtent}. The raw payload
 * never reaches the DOM — only its extent — so a real texture adds a few dozen bytes, not megabytes.
 * Unparseable input publishes `[]`/`{}`, the same verdict the compositor reaches. */
export function paint2dDocumentIdV1(documentSyncJson: string | undefined): string {
  try {
    return String((JSON.parse(documentSyncJson || "null") as { readonly id?: unknown } | null)?.id ?? "");
  } catch {
    return "";
  }
}

/** 🎨️ The layers that show pixels the surface already has. */
export function paint2dPixelLayerIdsV1(documentSyncJson: string | undefined, assetExtentsJson: string): readonly string[] {
  return pixelLayers(documentSyncJson, assetExtentsJson).filter((layer) => layer.imageKey !== null).map((layer) => layer.id);
}

export function paint2dPaintWitnessDom(documentSyncJson: string | undefined, assetsJson: string | undefined): { readonly layersJson: string; readonly assetsJson: string } {
  const layers = (() => {
    try {
      const parsed = JSON.parse(documentSyncJson || "null") as { readonly layers?: unknown } | null;
      return Array.isArray(parsed?.layers) ? parsed.layers : [];
    } catch {
      return [];
    }
  })();
  const extents = Object.fromEntries(Object.entries(parsePaint2dAssets(assetsJson || "{}")).map(([key, asset]) => [key, paint2dAssetExtent(asset)]));
  return { layersJson: JSON.stringify(layers), assetsJson: JSON.stringify(extents) };
}
//#endregion Paint2dPaintWitness

//#region Paint2dUtilities
function paint2dSelectionMethod(activeUtility: string): SelectionMarqueeMethod | null {
  if (activeUtility === "selectLayers" || activeUtility === "selectMarquee") return "rectangle";
  if (activeUtility === "selectLasso") return "lasso";
  return null;
}

function isPaint2dSelectionUtility(activeUtility: string): boolean {
  return activeUtility === "selectLayers" || activeUtility === "selectMarquee" || activeUtility === "selectLasso" || activeUtility === "selectWand";
}
//#endregion Paint2dUtilities

//#region Paint2dNoopSession
function noopPaint2dSession(): RasterWasmSession {
  return {
    gpuReady: () => false,
    attachCanvas: async () => undefined,
    setSize: () => {},
    renderFrame: () => false,
    renderProgressJson: () => JSON.stringify({pending:false,completed:0,total:0,error:null}),
    cancelRender: () => {},
    setCamera: () => {},
    wheelScreen: () => {},
    pointerDownScreen: () => {},
    pointerMoveScreen: () => {},
    pointerUpScreen: () => {},
    pointerCancelScreen: () => {},
    syncDocumentJson: () => {},
    uploadLayerImage: () => {},
    uploadRasterImageKey: () => {},
    shareRasterImageKey: () => false,
    releaseRasterImageKey: () => {},
    holdsRasterImageKey: () => false,
    setActiveUtility: () => {},
    setBrushSize: () => {},
    setBrushOpacity: () => {},
    syncInteraction: () => {},
    setCanvasThemeJson: () => {},
    cameraJson: () => '{"x":0,"y":0,"zoom":1}',
    setViewMode: () => {},
    pickTargetsAtScreenJson: () => "[]",
    pickLayerAtScreenJson: () => "null",
    marqueeHitsJson: () => "[]",
    navigatorFitCameraJson: () => '{"x":0,"y":0,"zoom":1}',
    navigatorViewportOverlayJson: () => '{"x":0,"y":0,"width":0,"height":0}',
    free: () => {},
  };
}
//#endregion Paint2dNoopSession

//#region Paint2dMarqueeOverlay
type Paint2dMarqueeOverlay =
  | { readonly coverage: SelectionMarqueeCoverage; readonly shape: "rect"; readonly rect: Paint2dScreenRect }
  | { readonly coverage: SelectionMarqueeCoverage; readonly shape: "polygon"; readonly points: readonly { readonly x: number; readonly y: number }[] };
//#endregion Paint2dMarqueeOverlay

//#region Paint2dCanvasSurface
/** 🪜️ The paint surface's root class. `isolate` keeps this host's own layer numbers — the navigator frame at
 * `z-20`, the full-bleed pointer overlay at `z-30` — inside its own stacking context, so they can never paint over
 * the window chrome or a floating pane beside it. Without it the `z-30` overlay hit-tested above both raster
 * windows' `Actions` chips inside `s` (ticket 26/09/23 S15); same law as `NODE_GRAPH_HOST_CLASS`. */
export const PAINT_2D_HOST_CLASS = "semio-paint-2d-canvas-surface isolate relative h-full min-h-0 min-w-0 w-full";

function Paint2dCanvasSurface({
  node,
  scene: published,
  onAction,
  requestContextMenu,
}: {
  readonly node: UiComponentSceneNode;
  readonly scene: Paint2dScene;
  readonly onAction: ComponentSceneHostProps["onAction"];
  readonly requestContextMenu?: (request: PluginContextMenuRequest) => Promise<readonly ContextMenuItemSpec[]>;
}) {
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const utilityRegister = useContext(WindowActiveUtilityContext);
  const readUtility = utilityRegister?.surfaceId === node.surfaceId ? utilityRegister.read : undefined;
  const readTool = utilityRegister?.surfaceId === node.surfaceId ? utilityRegister.readTool : undefined;
  /** 🤝️ The tool this surface took from the register itself, because the program kept publishing another one. */
  const [followed, setFollowed] = useState<Readonly<{ against: string; tool: string }> | null>(null);
  const chosenToolOf = () => {
    const utility = readUtility?.();
    return utility?.value ?? (published.viewMode === "navigator" || published.viewMode === "viewer" ? undefined : readTool?.()?.value) ?? "selectLayers";
  };
  const following = followed !== null && followed.against === published.activeUtility && followed.tool === chosenToolOf();
  if (followed !== null && !following) setFollowed(null);
  const scene = useMemo(() => following ? { ...published, activeUtility: followed.tool } : published, [published, following, followed]);
  const gestureGeneration = useRef<string | null>(null);
  const isViewer = scene.viewMode === "viewer";
  const utilityVersion = () => { const current = readUtility?.(), tool = scene.viewMode !== "navigator" && !isViewer && current?.value == null ? readTool?.() : undefined; return current || tool ? `${current?.generation ?? ""}:${current?.revision ?? 0}:${tool?.generation ?? ""}:${tool?.revision ?? 0}` : null; };
  const isNavigator = scene.viewMode === "navigator";
  const readInput = () => {
    const utility = readUtility?.();
    const tool = !isNavigator && !isViewer && utility?.value == null ? readTool?.() : undefined;
    const blocked = !following && (!!utility && (utility.pending || (utility.value === "panCanvas") !== (scene.activeUtility === "panCanvas"))
      || !!tool && (tool.pending || (tool.value !== null || tool.generation > 0) && (tool.value ?? "selectLayers") !== scene.activeUtility));
    return { utility, tool, blocked };
  };
  const inputPending = readInput().blocked;
  const readInputRef = useRef(readInput);
  readInputRef.current = readInput;
  const notify = useContext(TransientNoticePortContext);
  const resyncRef = useRef(() => {});
  const overflowRef = useRef(() => {});
  const [heldPress] = useState(() => createHeldPressV1({ blocked: () => readInputRef.current().blocked, overdue: () => resyncRef.current(), overflowed: () => overflowRef.current() }));
  useEffect(() => () => heldPress.dispose(), [heldPress]);
  /** ✋️ Keeps an input that the chosen tool has to answer until that tool is on screen. */
  const holdInput = (event: ReactPointerEvent<HTMLElement> | ReactKeyboardEvent<HTMLElement>, press: boolean) => {
    const native = event.nativeEvent, surface = event.currentTarget, target = event.target as Element, pointerId = "pointerId" in native ? (native as PointerEvent).pointerId : undefined;
    const copy = heldEventCopyV1(native);
    const held = heldPress.offer(() => {
      if (pointerId !== undefined && surface.hasPointerCapture?.(pointerId)) surface.releasePointerCapture(pointerId);
      const under = "clientX" in copy && typeof document.elementFromPoint === "function" ? document.elementFromPoint((copy as PointerEvent).clientX, (copy as PointerEvent).clientY) : null;
      (under && surface.contains(under) ? under : target.isConnected ? target : surface).dispatchEvent(copy);
    }, press);
    if (!held) return;
    if (press && pointerId !== undefined) surface.setPointerCapture?.(pointerId);
    event.preventDefault();
    event.stopPropagation();
  };
  const { i18n } = useTranslation();
  const navigatorLanguage = i18n.resolvedLanguage?.split("-")[0];
  const say = (words: Readonly<{ en: string; de: string }>, code: string) => {
    if (navigatorLanguage === "en" || navigatorLanguage === "de") notify?.(words[navigatorLanguage], "warning", code);
  };
  resyncRef.current = () => {
    const chosen = chosenToolOf();
    if (chosen === scene.activeUtility) return say({ en: "Still switching tools; your input is kept.", de: "Das Werkzeug wird noch gewechselt; deine Eingaben bleiben erhalten." }, "paint.tool-switching");
    setFollowed({ against: published.activeUtility, tool: chosen });
    say({ en: "The canvas had not switched to your tool yet; it uses it now.", de: "Die Zeichenfläche hatte dein Werkzeug noch nicht übernommen; jetzt verwendet sie es." }, "paint.tool-resynced");
  };
  overflowRef.current = () => say({ en: "Too much input while switching tools; part of it was not used.", de: "Zu viele Eingaben während des Werkzeugwechsels; ein Teil wurde nicht verwendet." }, "paint.input-overflow");
  const switchingTool = navigatorLanguage === "de" ? "Werkzeug wird gewechselt …" : navigatorLanguage === "en" ? "Switching tools…" : undefined;
  const navigatorLabel = navigatorLanguage === "de" ? "Rasternavigator" : navigatorLanguage === "en" ? "Raster navigator" : undefined;
  const viewerLabel = navigatorLanguage === "de" ? "Rasterbild" : navigatorLanguage === "en" ? "Raster image" : undefined;
  const viewerInstructions = navigatorLanguage === "de" ? "Pfeiltasten verschieben die Ansicht; Plus und Minus ändern den Zoom." : navigatorLanguage === "en" ? "Arrow keys move the view; plus and minus change zoom." : undefined;
  const containerRef = useRef<HTMLDivElement>(null);
  const sessionRef = useRef<RasterWasmSession | null>(null);
  const [cameraRef] = useState(() => observedCameraRefV1(parsePaint2dCameraJson(scene.cameraJson)));
  const documentSyncRef = useRef<string | null>(null);
  const assetsRef = useRef<string | null>(null);
  const slotsRef = useRef<string | null>(null);
  const [images] = useState(() => new Paint2dImageLedger(base64ToBytes));
  const [blankImages, setBlankImages] = useState("");
  const cameraHeldRef = useRef(false);
  const cameraFrameRef = useRef<number | null>(null);
  const marqueeRef = useRef<{ tracking: boolean; active: boolean; start: { x: number; y: number }; points: { x: number; y: number }[] }>({
    tracking: false,
    active: false,
    start: { x: 0, y: 0 },
    points: [],
  });
  const panRef = useRef<{ last: { x: number; y: number } } | null>(null);
  const sessionPanRef = useRef(false);
  useEffect(() => trackCanvasSpaceV1(() => containerRef.current), []);
  const recenterPointerRef = useRef<{ pointerId: number; targetWindowId: string } | null>(null);

  const [wasmSession, setWasmSession] = useState<RasterWasmSession | null>(null);
  const [attachError, setAttachError] = useState<string | null>(null);
  const [marqueeOverlay, setMarqueeOverlay] = useState<Paint2dMarqueeOverlay | null>(null);
  const [overlayRect, setOverlayRect] = useState<Paint2dScreenRect | null>(null);
  const [contextMenu, setContextMenu] = useState<(SurfaceContextMenuResult & { readonly x: number; readonly y: number }) | null>(null);
  const contextMenuTitleLabel = useLabel(contextMenu?.titleKey ?? "ui.surfaceContextMenu.paint");
  const canvasUnavailableLabel = useLabel("ui.host.canvasUnavailable");
  const paintWitness = useMemo(() => paint2dPaintWitnessDom(scene.documentSyncJson, scene.assetsJson), [scene.documentSyncJson, scene.assetsJson]);
  const viewSnap = useViewSnap(scene.documentSyncJson, paintWitness.assetsJson, scene.selectionJson, scene.editingOptions.viewAids, cameraRef);
  const placeholderLayers = useMemo(() => {
    const blank = new Set(blankImages ? (JSON.parse(blankImages) as string[]) : []);
    if (blank.size === 0) return [];
    try {
      return pixelLayers(scene.documentSyncJson, paintWitness.assetsJson).filter((layer) => layer.visible && layer.imageKey !== null && blank.has(layer.imageKey));
    } catch {
      return [];
    }
  }, [blankImages, scene.documentSyncJson, paintWitness.assetsJson]);
  const showPreview = useTransformPreview(sessionRef, scene.documentSyncJson, documentSyncRef);
  const showRetouchPreview = useTransformPreview(sessionRef, scene.documentSyncJson, documentSyncRef);
  const composited = useCallback(() => !sessionRef.current || (JSON.parse(sessionRef.current.renderProgressJson()) as { pending: boolean }).pending === false, []);
  const sampleComposite = useCallback((x: number, y: number, size: number) => sessionRef.current?.sampleComposite?.(x, y, size), []);

  const dispatch = useCallback(
    (action: string, args?: Record<string, unknown>, lifecycle?: ActionDispatchLifecycleV1) => {
      return onAction({ controllerId: node.controllerId, action, args: { surfaceId: node.surfaceId, ...args } }, lifecycle);
    },
    [node.controllerId, node.surfaceId, onAction],
  );
  const updateNavigatorOverlay = useCallback((camera: CanvasCamera) => {
    const rect = containerRef.current?.getBoundingClientRect();
    const viewport = parsePaint2dViewport(scene.compositeViewportJson);
    if (!rect || !viewport || !scene.compositeCameraJson) {
      setOverlayRect(null);
      return;
    }
    const composite = parsePaint2dCameraJson(scene.compositeCameraJson);
    const center = worldToScreenLogical(composite.x, composite.y, camera, rect.width, rect.height);
    const width = viewport.width * camera.zoom / composite.zoom;
    const height = viewport.height * camera.zoom / composite.zoom;
    setOverlayRect({ x: center.x - width / 2, y: center.y - height / 2, width, height });
  }, [scene.compositeCameraJson, scene.compositeViewportJson]);

  const previewCamera = useCallback((camera: CanvasCamera) => {
    cameraRef.current = camera;
    cameraHeldRef.current = true;
    sessionRef.current?.setCamera(camera.x, camera.y, camera.zoom);
    if (isNavigator) updateNavigatorOverlay(camera);
  }, [isNavigator, updateNavigatorOverlay]);

  const dispatchCamera = useCallback(() => {
    cameraHeldRef.current = false;
    dispatch("setCamera", { camera: cameraRef.current });
  }, [dispatch]);
  const dispatchCameraRef = useRef(dispatchCamera);
  dispatchCameraRef.current = dispatchCamera;
  /** 🎡️ Commits the first wheel step at once and the later ones at most once per animation frame. */
  const dispatchWheelCamera = useCallback(() => {
    cameraHeldRef.current = true;
    if (cameraFrameRef.current !== null) return;
    const commit = () => {
      dispatchCameraRef.current();
      cameraFrameRef.current = requestAnimationFrame(() => {
        cameraFrameRef.current = null;
        if (cameraHeldRef.current) commit();
      });
    };
    commit();
  }, []);
  useEffect(() => () => {
    if (cameraFrameRef.current === null) return;
    cancelAnimationFrame(cameraFrameRef.current);
    cameraFrameRef.current = null;
    if (cameraHeldRef.current) dispatchCameraRef.current();
  }, []);

  const onNavigatorKeyDown = useCallback((event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (isNavigator && event.key === "Enter" && scene.compositeWindowId) {
      event.preventDefault();
      event.stopPropagation();
      if (!event.repeat) {
        const { x, y } = cameraRef.current;
        dispatch("recenterComposite", { targetWindowId: scene.compositeWindowId, x, y });
      }
      return;
    }
    const camera = keyboardCameraStep(cameraRef.current, event.key);
    if (!camera) return;
    event.preventDefault();
    event.stopPropagation();
    previewCamera(camera);
    dispatchCamera();
  }, [dispatch, dispatchCamera, isNavigator, previewCamera, scene.compositeWindowId]);

  const mapContextMenu = useMapContextMenuSpecs(dispatch);
  const shellContextMenuFallback = useShellContextMenuFallback();

  useEffect(() => {
    if (!windowInstanceId) return;
    return registerIntroductionSurfaceResolver(windowElementId(windowInstanceId), {
      canvasPoint: (x, y) => {
        const container = containerRef.current;
        if (!container) return null;
        const rect = container.getBoundingClientRect();
        const screen = worldToScreenLogical(x, y, cameraRef.current, rect.width, rect.height);
        return { x: rect.left + screen.x, y: rect.top + screen.y, visible: true };
      },
    });
  }, [windowInstanceId]);

  //#region Session lifecycle
  useEffect(() => {
    let cancelled = false;
    let createdSession: RasterWasmSession | null = null;
    void createRasterSession().then((session) => {
      if (cancelled) {
        session.free();
        return;
      }
      createdSession = session;
      setWasmSession(session);
    });
    return () => {
      cancelled = true;
      createdSession?.free();
    };
  }, []);

  useEffect(() => {
    if (!wasmSession) return;
    let cancelled = false;
    const timer = setTimeout(() => {
      if (!cancelled && !wasmSession.gpuReady()) setAttachError("WebGPU did not initialize");
    }, 4000);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [wasmSession]);

  const framedRef = useRef<Paint2dFrameV1 | null>(null);
  const syncAll = useCallback(() => {
    const session = sessionRef.current;
    if (!session) return;
    if (documentSyncRef.current !== scene.documentSyncJson) {
      try {
        session.syncDocumentJson(scene.documentSyncJson);
        documentSyncRef.current = scene.documentSyncJson;
      } catch (error) {
        return;
      }
    }
    if (assetsRef.current !== scene.assetsJson || slotsRef.current !== scene.documentSyncJson) {
      const assets = parsePaint2dAssets(scene.assetsJson);
      images.sync(session, assets, paint2dImageSlots(scene.documentSyncJson));
      assetsRef.current = scene.assetsJson;
      slotsRef.current = scene.documentSyncJson;
      setBlankImages(JSON.stringify(Object.keys(assets).filter((key) => paint2dAssetAwaited(assets[key]) && !images.shows(key) && !images.first(key))));
    }
    session.setActiveUtility(scene.activeUtility);
    session.setBrushSize(scene.brushSize);
    session.setBrushOpacity(scene.brushOpacity);
    session.syncInteraction(scene.selectionJson, scene.hoveredId ?? null);
    session.setViewMode(scene.viewMode,parsePaint2dSelection(scene.selectionJson)[0]??null);
    if (cameraHeldRef.current) {
      if (isNavigator) updateNavigatorOverlay(cameraRef.current);
    } else if (isNavigator) {
      const rect = containerRef.current?.getBoundingClientRect();
      const cameraJson = scene.cameraJson || session.navigatorFitCameraJson(rect?.width || 1, rect?.height || 1);
      const navigatorCamera = parsePaint2dCameraJson(cameraJson);
      session.setCamera(navigatorCamera.x, navigatorCamera.y, navigatorCamera.zoom);
      cameraRef.current = navigatorCamera;
      updateNavigatorOverlay(navigatorCamera);
    } else if (paint2dNeedsFitV1(framedRef.current, paint2dFrameV1(scene.documentSyncJson))) {
      const rect = containerRef.current?.getBoundingClientRect();
      const fitted = parsePaint2dCameraJson(session.navigatorFitCameraJson(rect?.width || 1, rect?.height || 1));
      session.setCamera(fitted.x, fitted.y, fitted.zoom);
      cameraRef.current = fitted;
      dispatchCameraRef.current();
    } else {
      const sceneCamera = parsePaint2dCameraJson(scene.cameraJson);
      if (!paint2dCameraEqual(sceneCamera, cameraRef.current)) {
        session.setCamera(sceneCamera.x, sceneCamera.y, sceneCamera.zoom);
        cameraRef.current = sceneCamera;
      }
    }
    framedRef.current = paint2dFrameV1(scene.documentSyncJson) ?? framedRef.current;
    session.renderFrame();
  }, [isNavigator, scene.documentSyncJson, scene.assetsJson, scene.cameraJson, scene.selectionJson, scene.hoveredId, scene.activeUtility, scene.brushSize, scene.brushOpacity, scene.viewMode, updateNavigatorOverlay]);
  const syncAllRef = useRef(syncAll);
  syncAllRef.current = syncAll;

  useEffect(() => {
    syncAll();
  }, [syncAll]);

  const paint2dCanvasSurfaceShellScope = useShellScopeOptional();
  useCanvasAppearanceSync(
    () => {
      if (!sessionRef.current) return;
      syncSessionCanvasTheme(sessionRef.current);
      sessionRef.current.renderFrame();
    },
    true,
    paint2dCanvasSurfaceShellScope?.rootRef.current ?? undefined,
  );

  const onSessionReady = useCallback(
    (session: RasterWasmSession) => {
      sessionRef.current = session;
      documentSyncRef.current = null;
      assetsRef.current = null;
      images.reset();
      cameraHeldRef.current = false;
      cameraRef.current = { x: 0, y: 0, zoom: 1 };
      syncSessionCanvasTheme(session);
      syncAllRef.current();
    },
    [],
  );

  const onCancelRender = useCallback(() => {
    if (sessionRef.current) images.forgetUnheld(sessionRef.current);
    assetsRef.current = null;
  }, [images]);

  const sessionFactory = useCallback((): RasterWasmSession => wasmSession ?? noopPaint2dSession(), [wasmSession]);
  //#endregion Session lifecycle

  //#region CompositeViewportReporting
  const reportViewport = useEffectEvent((viewport: Paint2dViewportSize) => dispatch("setCompositeViewport", viewport));
  useEffect(() => {
    if (isNavigator) return;
    const container = containerRef.current;
    if (!container) return;
    let active = true;
    let last: Paint2dViewportSize = { width: 0, height: 0 };
    const report = () => {
      if (!active) return;
      const rect = container.getBoundingClientRect();
      const width = Math.round(rect.width);
      const height = Math.round(rect.height);
      if (width === last.width && height === last.height) return;
      last = { width, height };
      reportViewport(last);
    };
    report();
    const observer = new ResizeObserver(report);
    observer.observe(container);
    return () => {
      active = false;
      observer.disconnect();
    };
  }, [isNavigator, node.controllerId, node.surfaceId, windowInstanceId]);
  //#endregion CompositeViewportReporting

  //#region PickInteraction
  const clientPoint = useCallback((event: { readonly clientX: number; readonly clientY: number }): { readonly x: number; readonly y: number } => {
    const rect = containerRef.current?.getBoundingClientRect();
    return { x: event.clientX - (rect?.left ?? 0), y: event.clientY - (rect?.top ?? 0) };
  }, []);

  const pickInteraction = useCanvasPickInteraction({
    resolveTargetsAtClient: (client) => {
      const session = sessionRef.current;
      const container = containerRef.current;
      if (!session || !container) return [];
      const rect = container.getBoundingClientRect();
      const point = { x: client.x - rect.left, y: client.y - rect.top };
      try {
        const targets = JSON.parse(session.pickTargetsAtScreenJson(point.x, point.y)) as Paint2dPickTarget[];
        return targets.map((target) => ({ ...target, label: target.id }));
      } catch {
        return [];
      }
    },
    onHoverFocus: (focus) => {
      const session = sessionRef.current;
      if (!session) return;
      const id = focus.target?.id ?? null;
      session.syncInteraction(scene.selectionJson, id);
      session.renderFrame();
      dispatch("interactionHover", world3dHoverActionArgs(PAINT2D_INTERACTION_DOMAIN, PAINT2D_LAYER_GRANULARITY, id));
    },
    onSelectTarget: (target, request) => {
      const mergeMode = marqueeModeFromModifiers(
        {
          shiftKey: request.modifiers?.shift === true,
          ctrlKey: request.modifiers?.ctrl === true,
          metaKey: request.modifiers?.meta === true,
        },
        paint2dCanvasSurfaceShellScope?.selection(windowInstanceId).get(),
      );
      dispatch("interactionSelect", world3dSelectionActionArgs(PAINT2D_INTERACTION_DOMAIN, PAINT2D_LAYER_GRANULARITY, selectionMergeIds(mergeMode, parsePaint2dSelection(scene.selectionJson), [target.id]), mergeMode));
    },
  });
  //#endregion PickInteraction

  //#region Marquee
  const selectionMethod = paint2dSelectionMethod(scene.activeUtility);

  const updateMarqueeOverlay = useCallback(
    (point: { readonly x: number; readonly y: number }) => {
      if (!selectionMethod) return;
      const marquee = marqueeRef.current;
      const points = selectionMethod === "lasso" ? marquee.points : [marquee.start, point];
      const coverage = marqueeCoverageFromGesture({ method: selectionMethod, startX: marquee.start.x, endX: point.x, path: points });
      if (selectionMethod === "lasso") {
        setMarqueeOverlay({ coverage, shape: "polygon", points });
        return;
      }
      const rect = screenRectFromPoints(points);
      if (!rect) return;
      setMarqueeOverlay({ coverage, shape: "rect", rect });
    },
    [selectionMethod],
  );

  const commitMarqueeSelection = useCallback(
    (point: { readonly x: number; readonly y: number }, mergeMode: MergeMode) => {
      const session = sessionRef.current;
      if (isViewer || !session) return;
      const marquee = marqueeRef.current;
      const points = selectionMethod === "lasso" ? [...marquee.points, point] : [marquee.start, point];
      const coverage = marqueeCoverageFromGesture({ method: selectionMethod ?? "rectangle", startX: marquee.start.x, endX: point.x, path: points });
      try {
        const hits = JSON.parse(session.marqueeHitsJson(JSON.stringify({ points, crossing: coverage === "partial" }))) as string[];
        dispatch("interactionSelect", world3dSelectionActionArgs(PAINT2D_INTERACTION_DOMAIN, PAINT2D_LAYER_GRANULARITY, selectionMergeIds(mergeMode, parsePaint2dSelection(scene.selectionJson), hits), mergeMode));
      } catch {}
    },
    [dispatch, isViewer, scene.selectionJson, selectionMethod],
  );
  //#endregion Marquee

  //#region Pointer
  const [gestureRecognizer] = useState(() => new GestureRecognizer());
  const containerSize = useCallback((): { readonly width: number; readonly height: number } => {
    const rect = containerRef.current?.getBoundingClientRect();
    return { width: rect?.width ?? 0, height: rect?.height ?? 0 };
  }, []);

  const onPointerDown = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      const point = clientPoint(event);
      const session = sessionRef.current;
      if (gestureRecognizer.pointers.length === 0) gestureGeneration.current = utilityVersion();
      const verdict = gestureRecognizer.down({ pointerId: event.pointerId, x: point.x, y: point.y });
      if (verdict.kind === "pinchBegin") {
        panRef.current = null;
        sessionPanRef.current = false;
        recenterPointerRef.current = null;
        marqueeRef.current = { tracking: false, active: false, start: point, points: [] };
        setMarqueeOverlay(null);
        if (!isNavigator && !isViewer) pickInteraction.onCanvasPointerCancel();
        for (const tracked of gestureRecognizer.pointers) event.currentTarget.setPointerCapture(tracked.pointerId);
        if (!isNavigator && session) {
          session.pointerCancelScreen();
          session.renderFrame();
        }
        return;
      }
      if (verdict.kind !== "single") return;
      const spacePan = event.button === 0 && canvasSpaceHeldV1(event.currentTarget);
      if (event.button === 1 || spacePan || ((isNavigator || isViewer) && event.button === 0 && scene.activeUtility === "panCanvas")) {
        if (isNavigator || isViewer) panRef.current = { last: point };
        else if (session) {
          sessionPanRef.current = true;
          session.pointerDownScreen(point.x, point.y, 1);
        }
        event.currentTarget.setPointerCapture(event.pointerId);
        return;
      }
      if (isNavigator) {
        if (event.button === 0 && scene.compositeWindowId) {
          recenterPointerRef.current = { pointerId: event.pointerId, targetWindowId: scene.compositeWindowId };
          event.currentTarget.setPointerCapture(event.pointerId);
        }
        return;
      }
      if (isViewer || !session) return;
      if (isPaint2dSelectionUtility(scene.activeUtility)) {
        pickInteraction.onCanvasPointerDown({ x: event.clientX, y: event.clientY });
        if (selectionMethod) marqueeRef.current = { tracking: true, active: false, start: point, points: [point] };
        return;
      }
      session.pointerDownScreen(point.x, point.y, event.button);
      session.renderFrame();
    },
    [clientPoint, gestureRecognizer, isNavigator, isViewer, pickInteraction, readUtility, readTool, scene.activeUtility, scene.compositeWindowId, selectionMethod],
  );

  const staleGesture = () => gestureGeneration.current !== null && utilityVersion() !== gestureGeneration.current;
  const cancelStaleGesture = () => {
    for (const tracked of [...gestureRecognizer.pointers]) gestureRecognizer.up(tracked.pointerId);
    gestureGeneration.current = null;
    panRef.current = null;
    recenterPointerRef.current = null;
    marqueeRef.current = { tracking: false, active: false, start: { x: 0, y: 0 }, points: [] };
    setMarqueeOverlay(null);
    if (!isNavigator && !isViewer) pickInteraction.onCanvasPointerCancel();
    if (cameraHeldRef.current && !isNavigator && !isViewer) dispatchCamera();
    cameraHeldRef.current = false;
    sessionRef.current?.pointerCancelScreen();
    sessionRef.current?.renderFrame();
  };

  const onPointerMove = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (staleGesture()) { cancelStaleGesture(); return; }
      const point = clientPoint(event);
      const session = sessionRef.current;
      const verdict = gestureRecognizer.move({ pointerId: event.pointerId, x: point.x, y: point.y });
      if (verdict.kind === "pinch") {
        const size = containerSize();
        const camera = isNavigator || !session ? cameraRef.current : parsePaint2dCameraJson(session.cameraJson());
        previewCamera(canvasPinchCamera(camera, verdict.step, size.width, size.height));
        return;
      }
      if (verdict.kind !== "single") return;
      const pan = panRef.current;
      if (pan) {
        const camera = cameraRef.current;
        panRef.current = { last: point };
        previewCamera({
          x: camera.x - (point.x - pan.last.x) / camera.zoom,
          y: camera.y - (point.y - pan.last.y) / camera.zoom,
          zoom: camera.zoom,
        });
        return;
      }
      if (isNavigator || isViewer || !session) return;
      const marquee = marqueeRef.current;
      if (!sessionPanRef.current && marquee.tracking) {
        const distance = Math.hypot(point.x - marquee.start.x, point.y - marquee.start.y);
        if (!marquee.active && distance >= PAINT_2D_MARQUEE_THRESHOLD_PX) marquee.active = true;
        if (marquee.active) {
          if (selectionMethod === "lasso") marquee.points = [...marquee.points, point];
          updateMarqueeOverlay(point);
        }
      }
      if (!sessionPanRef.current && isPaint2dSelectionUtility(scene.activeUtility) && !pickInteraction.pickMenuOpen) {
        pickInteraction.onCanvasPointerMove({ x: event.clientX, y: event.clientY });
        return;
      }
      session.pointerMoveScreen(point.x, point.y);
      const nextCamera = parsePaint2dCameraJson(session.cameraJson());
      if (!paint2dCameraEqual(nextCamera, cameraRef.current)) {
        cameraRef.current = nextCamera;
        cameraHeldRef.current = true;
      }
    },
    [clientPoint, containerSize, dispatch, gestureRecognizer, isNavigator, isViewer, pickInteraction, previewCamera, readUtility, readTool, scene.activeUtility, selectionMethod, updateMarqueeOverlay],
  );

  const onPointerUp = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (staleGesture()) { cancelStaleGesture(); return; }
      if (!gestureRecognizer.pointers.some(pointer => pointer.pointerId === event.pointerId)) return;
      gestureGeneration.current = null;
      const point = clientPoint(event);
      const session = sessionRef.current;
      if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
      const verdict = gestureRecognizer.up(event.pointerId);
      if (verdict.kind === "pinchEnd") dispatchCamera();
      if (verdict.kind !== "single") return;
      if (panRef.current) {
        panRef.current = null;
        dispatchCamera();
        return;
      }
      if (isNavigator) {
        const gesture = recenterPointerRef.current;
        if (gesture?.pointerId === event.pointerId) {
          recenterPointerRef.current = null;
          const size = containerSize();
          const world = screenToWorldLogical(point.x, point.y, cameraRef.current, size.width, size.height);
          dispatch("recenterComposite", { targetWindowId: gesture.targetWindowId, ...world });
        }
        return;
      }
      if (!session) return;
      if (sessionPanRef.current) {
        sessionPanRef.current = false;
        session.pointerUpScreen(point.x, point.y);
        session.renderFrame();
        dispatchCamera();
        return;
      }
      if (cameraHeldRef.current) dispatchCamera();
      const marquee = marqueeRef.current;
      if (marquee.tracking) {
        if (marquee.active) {
          const mergeMode = marqueeModeFromModifiers({ shiftKey: event.shiftKey, ctrlKey: event.ctrlKey, metaKey: event.metaKey }, paint2dCanvasSurfaceShellScope?.selection(windowInstanceId).get());
          commitMarqueeSelection(point, mergeMode);
        }
        marqueeRef.current = { tracking: false, active: false, start: point, points: [] };
        setMarqueeOverlay(null);
      }
      if (isPaint2dSelectionUtility(scene.activeUtility)) {
        pickInteraction.onCanvasPointerUp({ x: event.clientX, y: event.clientY }, { shift: event.shiftKey, ctrl: event.ctrlKey, meta: event.metaKey, alt: event.altKey });
        return;
      }
      session.pointerUpScreen(point.x, point.y);
      session.renderFrame();
    },
    [clientPoint, commitMarqueeSelection, containerSize, dispatch, dispatchCamera, paint2dCanvasSurfaceShellScope, windowInstanceId, gestureRecognizer, isNavigator, isViewer, pickInteraction, readUtility, readTool, scene.activeUtility],
  );

  const onPointerCancel = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      gestureGeneration.current = null;
      sessionPanRef.current = false;
      const session = sessionRef.current;
      if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
      const verdict = gestureRecognizer.up(event.pointerId);
      if (verdict.kind === "pinchEnd") dispatchCamera();
      if (verdict.kind !== "single") return;
      if (cameraHeldRef.current && !isNavigator && !isViewer) dispatchCamera();
      cameraHeldRef.current = false;
      panRef.current = null;
      recenterPointerRef.current = null;
      marqueeRef.current = { tracking: false, active: false, start: { x: 0, y: 0 }, points: [] };
      setMarqueeOverlay(null);
      if (!isNavigator && !isViewer) pickInteraction.onCanvasPointerCancel();
      if (isNavigator || isViewer || !session) return;
      session.pointerCancelScreen();
      session.renderFrame();
    },
    [dispatchCamera, gestureRecognizer, isNavigator, isViewer, pickInteraction],
  );

  const onWheel = useCallback(
    (event: ReactWheelEvent<HTMLDivElement>) => {
      event.preventDefault();
      const point = clientPoint(event);
      const session = sessionRef.current;
      if (isNavigator || isViewer) {
        const size = containerSize();
        const next = wheelCameraAtScreen(cameraRef.current, point.x, point.y, event.deltaY, size.width, size.height);
        previewCamera(next);
        dispatchWheelCamera();
        return;
      }
      if (!session) return;
      session.wheelScreen(point.x, point.y, event.deltaY);
      const nextCamera = parsePaint2dCameraJson(session.cameraJson());
      cameraRef.current = nextCamera;
      dispatchWheelCamera();
    },
    [clientPoint, containerSize, dispatchWheelCamera, isNavigator, isViewer, previewCamera],
  );

  /** 🖱️ Pick targets fresh at the click point via the raster wasm session (mirrors `pickInteraction.resolveTargetsAtClient`) — raster layers have no live pick/hover state cached in React, so hits are recomputed here rather than reused. */
  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      event.preventDefault();
      if (isNavigator || isViewer || !requestContextMenu) return;
      event.stopPropagation();
      const session = sessionRef.current;
      const point = clientPoint(event);
      let targets: Paint2dPickTarget[] = [];
      if (session) {
        try {
          targets = JSON.parse(session.pickTargetsAtScreenJson(point.x, point.y)) as Paint2dPickTarget[];
        } catch {
          targets = [];
        }
      }
      const hits = targets.map((target) => ({ domain: target.domain, id: target.id }));
      const selectionIds = parsePaint2dSelection(scene.selectionJson);
      void (async () => {
        const menu = await openSurfaceContextMenu(
          requestContextMenu,
          {
            menu: { id: "paint2d", args: null },
            surface: {
              surfaceId: node.surfaceId,
              kind: "paint2d",
              hits,
              selection: selectionIds.length > 0 ? [{ domain: "layer", ids: selectionIds }] : [],
            },
            windowInstanceId: windowInstanceId ?? undefined,
            point: { x: event.clientX, y: event.clientY },
          },
          mapContextMenu,
          shellContextMenuFallback,
        );
        setContextMenu({ x: event.clientX, y: event.clientY, ...menu });
      })();
    },
    [clientPoint, isNavigator, isViewer, mapContextMenu, node.surfaceId, requestContextMenu, scene.selectionJson, shellContextMenuFallback, windowInstanceId],
  );
  //#endregion Pointer

  return (
    <Surface ref={containerRef} data-utility-context-surface={utilityRegister?.surfaceId} data-utility-reader={readUtility ? "available" : "unavailable"} data-scene-utility={scene.activeUtility} data-tool-transition={inputPending ? "pending" : undefined} onPointerDownCapture={event => {
      const { utility, tool, blocked } = readInput();
      event.currentTarget.dataset.utilityInput = JSON.stringify({ value: utility?.value, generation: utility?.generation, pending: utility?.pending, tool: tool?.value, toolGeneration: tool?.generation, toolPending: tool?.pending, blocked });
      holdInput(event, true);
    }} onPointerMoveCapture={event => holdInput(event, false)} onPointerUpCapture={event => holdInput(event, false)} onPointerCancelCapture={event => holdInput(event, false)} onKeyDownCapture={event => {
      if (event.target instanceof HTMLElement && event.target.hasAttribute("data-pixel-editing") && (event.key === "Enter" || event.key === " ") && !event.ctrlKey && !event.metaKey && !event.altKey) holdInput(event, true);
    }} className={PAINT_2D_HOST_CLASS} data-controller-id={node.controllerId} data-surface-id={node.surfaceId} data-view-mode={scene.viewMode} data-layers-json={paintWitness.layersJson} data-assets-json={paintWitness.assetsJson}>
      <Paint2dWasmCanvas sessionFactory={sessionFactory} onSessionReady={onSessionReady} onCancel={onCancelRender} />
      {inputPending && switchingTool && <p role="status" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs">{switchingTool}</p>}
      {attachError ? (
        <div className="absolute inset-0 flex items-center justify-center text-xs text-muted-foreground">
          {canvasUnavailableLabel}: {attachError}
        </div>
      ) : null}
      <Paint2dImagePlaceholders layers={placeholderLayers} camera={cameraRef} />
      {marqueeOverlay?.shape === "rect" ? <SelectionMarquee coverage={marqueeOverlay.coverage} shape="rect" rect={marqueeOverlay.rect} /> : null}
      {marqueeOverlay?.shape === "polygon" ? <SelectionMarquee coverage={marqueeOverlay.coverage} shape="polygon" points={marqueeOverlay.points} /> : null}
      {isNavigator && overlayRect ? <div className="pointer-events-none absolute z-20 border-2 border-accent" style={{ left: overlayRect.x, top: overlayRect.y, width: overlayRect.width, height: overlayRect.height }} /> : null}
      <div
        data-paint2d-input=""
        tabIndex={isNavigator || isViewer ? 0 : undefined}
        role={isNavigator || isViewer ? "application" : undefined}
        aria-label={isNavigator ? navigatorLabel : isViewer ? viewerLabel : undefined}
        aria-description={isViewer ? viewerInstructions : undefined}
        onKeyDown={isNavigator || isViewer ? onNavigatorKeyDown : undefined}
        className="absolute inset-0 z-30 touch-none"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerCancel}
        onPointerLeave={isNavigator || isViewer ? undefined : () => pickInteraction.onCanvasPointerLeave()}
        onWheel={onWheel}
        onContextMenu={onContextMenu}
      />
      {!isNavigator && !isViewer ? (
        <CanvasPickMenu request={pickInteraction.pickMenu} hoveredKey={pickInteraction.menuHoveredKey} onHoverKey={pickInteraction.onMenuHoverKey} onPick={pickInteraction.onMenuPick} onDismiss={pickInteraction.dismissPickMenu} />
      ) : null}
      {!isNavigator && !isViewer && <PixelEditingOverlay sampleComposite={sampleComposite} suspended={contentTools.has(scene.activeUtility) || scene.activeUtility === "zoomCanvas"} documentJson={scene.documentSyncJson} assetsJson={scene.assetsJson} assetExtentsJson={paintWitness.assetsJson} selectionJson={scene.selectionJson} pixelSelectionJson={scene.pixelSelectionJson} activeUtility={scene.activeUtility} readUtility={readUtility} readTool={readTool} brushSize={scene.brushSize} brushOpacity={scene.brushOpacity} brushColor={scene.brushColor} paintTarget={scene.paintTarget} maskValue={scene.maskValue} selectionMerge={scene.selectionMerge} brushHardness={scene.brushHardness} paintTools={scene.editingOptions.paintTools} camera={cameraRef} container={containerRef} dispatch={dispatch} onWheel={onWheel} onCameraChange={(next,ended)=>{previewCamera(next);if(ended)dispatchCamera();}} onPreview={showRetouchPreview} composited={composited} />}
      {!isNavigator && <Paint2dPendingImports controllerId={node.controllerId} documentId={paint2dDocumentIdV1(scene.documentSyncJson)} layerIds={paint2dPixelLayerIdsV1(scene.documentSyncJson, paintWitness.assetsJson)} camera={cameraRef} />}
      {!isNavigator && !isViewer && <ContentEditingOverlay documentJson={scene.documentSyncJson} assetExtentsJson={paintWitness.assetsJson} activeUtility={scene.activeUtility} shapeKind={scene.editingOptions.paintTools?.shapeKind ?? "rectangle"} shapeSides={scene.editingOptions.paintTools?.shapeSides ?? 3} textEdit={scene.textEdit} camera={cameraRef} container={containerRef} dispatch={dispatch} />}
      {!isNavigator && !isViewer && isTransformTool(scene.activeUtility) && <TransformOverlay tool={scene.activeUtility} documentJson={scene.documentSyncJson} assetsJson={scene.assetsJson} assetExtentsJson={paintWitness.assetsJson} selectionJson={scene.selectionJson} pixelSelectionJson={scene.pixelSelectionJson} paintTarget={scene.paintTarget} camera={cameraRef} container={containerRef} dispatch={dispatch} onWheel={onWheel} onPreview={showPreview} snap={viewSnap} autoSelect={scene.editingOptions.viewAids?.autoSelect ?? true} pick={at => JSON.parse(sessionRef.current?.pickLayerAtScreenJson(at[0], at[1]) ?? "null")} />}
      {!isNavigator && !isViewer && scene.activeUtility === "zoomCanvas" && <ZoomOverlay camera={cameraRef} container={containerRef} onCameraChange={(next, ended) => { previewCamera(next); if (ended) dispatchCamera(); }} onWheel={onWheel} />}
      {!isNavigator && !isViewer && <ViewAidsOverlay documentJson={scene.documentSyncJson} assetExtentsJson={paintWitness.assetsJson} aids={scene.editingOptions.viewAids} grabGuides={scene.activeUtility === "selectLayers"} camera={cameraRef} container={containerRef} dispatch={dispatch} onWheel={onWheel} />}
      <ContextMenuController
        title={contextMenuTitleLabel}
        open={contextMenu != null}
        position={contextMenu ?? { x: 0, y: 0 }}
        items={contextMenu?.items ?? []}
        onOpenChange={(open) => {
          if (!open) setContextMenu(null);
        }}
      />
    </Surface>
  );
}
//#endregion Paint2dCanvasSurface

//#region Paint2dWasmCanvas
/** 🖼️ Minimal canvas-attach wrapper (no pointer forwarding — {@link Paint2dCanvasSurface} owns pointer/wheel routing). Paints on
 * demand through the one shared scheduler: the owner's handle ({@link frameDemandingSessionV1}) invalidates on every call
 * and paints at once on `renderFrame`, so an idle raster canvas paints nothing (ticket 26/09/23 F1: it repainted every
 * animation frame — 60 frames/s and 120 rAF/s for the composite + navigator windows of one idle raster editor). */
function Paint2dWasmCanvas({ sessionFactory, onSessionReady, onCancel }: { readonly sessionFactory: () => RasterWasmSession; readonly onSessionReady: (session: RasterWasmSession) => void; readonly onCancel: () => void }) {
  const {i18n}=useTranslation();
  const language=i18n.resolvedLanguage?.split("-")[0];
  const text=language==="en"?{rendering:"Rendering image",cancel:"Cancel rendering",failed:"Image rendering failed"}:language==="de"?{rendering:"Bild wird gerendert",cancel:"Rendern abbrechen",failed:"Bild konnte nicht gerendert werden"}:null;
  const [progress,setProgress]=useState<{pending:boolean;completed:number;total:number;error:string|null}>({pending:false,completed:0,total:0,error:null});
  const cancelRef=useRef<()=>void>(()=>{});
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container) return;
    const session = sessionFactory();
    const scheduler = createDemandFrameScheduler(() => {
      try {
        const started=performance.now();
        let pending=session.renderFrame();
        while(pending&&performance.now()-started<PAINT2D_RENDER_BUDGET_MILLISECONDS)pending=session.renderFrame();
        setProgress(JSON.parse(session.renderProgressJson()));
        if(pending)scheduler.invalidate();
      }catch(error){setProgress({pending:false,completed:0,total:0,error:String(error)});}
    });
    cancelRef.current=()=>{session.cancelRender();scheduler.paintNow();};
    onSessionReady(frameDemandingSessionV1(session, scheduler));
    const measure = () => {
      const { width, height } = container.getBoundingClientRect();
      return { width: Math.max(1, Math.round(width)), height: Math.max(1, Math.round(height)), dpr: Math.max(1, globalThis.devicePixelRatio || 1) };
    };
    let size = measure();
    resizeCanvasBackingStore(canvas, size.width, size.height, size.dpr);
    let disposed = false;
    let observer: ResizeObserver | undefined;
    const resize = () => {
      if (disposed) return false;
      const next = measure();
      if (next.width === size.width && next.height === size.height && next.dpr === size.dpr) return false;
      resizeCanvasBackingStore(canvas, next.width, next.height, next.dpr);
      session.setSize(next.width, next.height, next.dpr);
      size = next;
      return true;
    };
    void session
      .attachCanvas(canvas, size.width, size.height, size.dpr)
      .then(() => {
        if (disposed) return;
        syncSessionCanvasTheme(session);
        resize();
        scheduler.paintNow();
        observer = new ResizeObserver(() => { if (resize()) scheduler.paintNow(); });
        observer.observe(container);
      })
      .catch(() => {});
    return () => {
      disposed = true;
      scheduler.dispose();
      observer?.disconnect();
    };
  }, [onSessionReady, sessionFactory]);

  return (
    <div ref={containerRef} className="absolute inset-0">
      <canvas ref={canvasRef} className="block h-full w-full touch-none" />
      {text && progress.pending && (
        <SharedBorderRow overlay="chip" className="absolute left-1/2 top-10 z-50 max-w-[calc(100%-1rem)] -translate-x-1/2 flex-wrap text-sm" role="status">
          <SharedBorderRowCell>{text.rendering}</SharedBorderRowCell>
          <SharedBorderRowCell><progress aria-label={text.rendering} max={Math.max(1, progress.total)} value={progress.completed} /></SharedBorderRowCell>
          <button data-shared-border-cell="" type="button" className="px-single" onClick={() => { onCancel(); cancelRef.current(); }}>{text.cancel}</button>
        </SharedBorderRow>
      )}
      {text&&progress.error&&<SharedBorderRow overlay="chip" className="absolute left-1/2 top-10 z-50 max-w-[calc(100%-1rem)] -translate-x-1/2 p-2 text-sm" role="alert">{text.failed}: {progress.error}</SharedBorderRow>}
    </div>
  );
}
//#endregion Paint2dWasmCanvas

//#region Paint2dHost
export function Paint2dHost({ node, onAction, requestContextMenu }: ComponentSceneHostProps) {
  const scene = node.paint2d;
  useEffect(() => scene ? retainPaint2dAssetCacheV1() : undefined, [!!scene]);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  if (!scene) return <div className="semio-paint-2d-empty">{emptySceneLabel}</div>;
  return <Paint2dCanvasSurface node={node} scene={scene} onAction={onAction} requestContextMenu={requestContextMenu} />;
}
//#endregion Paint2dHost
//#endregion 🔖️Paint2dHost
