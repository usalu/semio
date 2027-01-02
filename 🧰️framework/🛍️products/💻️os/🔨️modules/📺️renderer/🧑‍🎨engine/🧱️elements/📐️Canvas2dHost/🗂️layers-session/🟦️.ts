import { pointerPressButtonV1 } from "@semio-tech/ui/modules/keybinding-text-interpretation";
import { canvasInteractionV1, canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { canvasTextFramingV1 } from "../📷️text-framing/🟦️.ts";
/** 🗂️ Canvas2dHost JSON layers session: the class that interprets a `layersJson` scene into the retained canvas, its hit testing, selection and drawing. */
import { LOST_KEY_RELEASE_MS } from "../../🚦️input-order/🟦️.ts";
import { nextCanvasInputOrderV1 } from "../../🏛️ShellHost/🧰️tool-choice/🟦️.ts";
import { CANVAS_WHEEL_SCROLL_HOLD_MS, canvasContentBoundsV1, canvasSelectedIdsV1, canvasSelectionBoundsV1, canvasSpaceHeldV1, canvasWheelIntentV1, type CanvasWheelInputV1 } from "../🧭️navigation/🟦️.ts";
import { canvasImageBoundsV1 } from "../🧭️navigation/📐️content-bounds/🟦️.ts";
import { canvasImageSizeV1, canvasImageSource, createRetainedCanvasContentBox, drawCanvasOriginalV1, drawSceneNode, paintCompositedLayers, isDecodedImage } from "../🎨️paint/🟦️.ts";
import { CanvasEffectCache } from "../🎨️paint/✨️effects/🟦️.ts";
import { canvasOriginalImageInfo, readCanvasOriginal, type CanvasOriginalPort, type CanvasOriginalSelector } from "../📦️original-port/🟦️.ts";
import { readCanvasInkPalette } from "../🖋️ink/🟦️.ts";
import { type WasmCanvasSession, type CanvasInputModifiers, type CanvasInputSampleV1 } from "@semio-tech/framework/canvas/react-renderer";
import { canvas2dLayerRecords, fitCanvasFrame, type Canvas2dFrameInsets, type Canvas2dFraming, type MergeMode, type PinchStep } from "@semio-tech/framework";
import { type CanvasCamera, canvasPinchCamera, sameCanvasCamera, screenToWorldLogical, wheelCameraAtScreen, zoomCameraAtScreen } from "../📷️camera-math/🟦️.ts";
import { canvasLayerDisplayLabel, type Canvas2dGumballGhostShape, type CanvasLayerRecord, drawBoundsLayer, drawGumballGhost, drawLocalDrag, drawInfiniteCanvasGrid, layerBounds, layerColorCss, readCanvas2dSurfaceColors } from "../🖍️layer-paint/🟦️.ts";
import { type CanvasPointerDispatch, type CanvasPointerExtra, type CanvasPointerGestureLane, type CanvasPointerSample, createCanvasPointerGestureLane, keepsGesturePathV1, createFrameCoalescer, localDragPath, modifiersForSelectionMode, pointerSample } from "../👆️pointer-lane/🟦️.ts";
import { canvasRulerAtV1, drawCanvasGridGuideV1, drawCanvasRulersV1 } from "../📏️guides/🟦️.ts";
import { center, hitLayersAt, drawPendingSelection, hitLayerAt, LOCAL_PICK_TOLERANCE_PX, layersInPolygon, pendingSelectionShapes, pickArgs, pickSelectArgs, pickTargetId, picksOnClick, type LocalPoint, type PendingSelectionShape } from "../🎯️local-select/🟦️.ts";
import { drawsOnDragV1, lostGesturesV1 } from "../🫥️lost-gesture/🟦️.ts";
import { registerGestureLaneV1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { canvasForcedRecordV1, canvasRgbaCssV1, readCanvasSystemColorsV1 } from "../🌓️forced-colors/🟦️.ts";
import { countRuntime } from "../../../../../../../../🔨️modules/🎭️actor/🩺️diagnostics/🟦️.ts";

//#region 🔖️Canvas2dHost
//#region JsonLayersCanvasSession
const shownDrawings = new Map<string, string>();
/** 🎥️ Per window, the framing revision of the drawing a view-keeping picture showed last: another one is fitted, and that fit replaces the kept view. */
const shownKept = new Map<string, number>();

/** ⌨️ Milliseconds after the last arrow key is released before a nudge burst is sent as one edit. */
const NUDGE_IDLE_MS = 400;
const NUDGE_KEYS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

type MovedBody = { readonly at: LocalPoint; readonly radius: number };

/** 👣️ The arrow keys pressed in one go over one selection: their summed offset in layer units. */
type NudgeBurst = { readonly action: string; readonly ids: readonly string[]; readonly bodies: readonly MovedBody[]; readonly keys: Set<string>; dx: number; dy: number; timer: ReturnType<typeof setTimeout> | null };

/** ✊️ A drag the host runs itself on a canvas that selects on click: a marquee over empty canvas, or the move of what was pressed. */
type HostDrag =
  | { readonly kind: "region"; readonly modifiers?: CanvasInputModifiers }
  | { readonly kind: "move"; readonly action: string; readonly ids: readonly string[]; readonly from: LocalPoint; readonly press: LocalPoint; readonly bodies: readonly MovedBody[] };

/** 🖱️ Pixels a primary press may move before it becomes a pan rather than a pick. */
const CANVAS_PAN_DRAG_THRESHOLD_PX = 4;
const MAX_ACTIVE_IMAGE_DECODES = 4;
const MAX_OUTSTANDING_IMAGE_DECODES = MAX_ACTIVE_IMAGE_DECODES * 2;
const IMAGE_DECODE_RETRY_MS = 120;
/** 📷️ Stored originals read and decoded at once. */
const MAX_ACTIVE_ORIGINAL_LOADS = 4;
/** 🔲️ Most decoded pixels of the originals a canvas holds at once. */
const MAX_HELD_ORIGINAL_PIXELS = 67_108_864;
/** 🧲️ The marquee colours (the guest drew the same rgba before the host took the preview over). */
const LOCAL_DRAG_STROKE = "rgba(56, 189, 248, 0.9)";
const LOCAL_DRAG_FILL = "rgba(56, 189, 248, 0.12)";
/** 📐️ Screen pixels left free around what fit frames. */
const CANVAS_FIT_PADDING_PX = 32;
/** 🖼️ Longest side a canvas asks a stored preview for before it asks for the original. */
const ORIGINAL_PREVIEW_SIDE = 1024;
/** ⏳️ Milliseconds a pending selection may outlive the press when the app never answers with a new selection overlay. */
const PENDING_SELECTION_TTL_MS = 1500;

export type CanvasPhysicalPressV1 = (kind: "release" | "double", x: number, y: number) => void;

function invisibleNormalScope(layer: CanvasLayerRecord): boolean {
  return layer.groups?.some(group => group.opacity === 0 && group.blendMode === "normal") ?? false;
}

export class JsonLayersCanvasSession implements WasmCanvasSession {
  private primaryPointerId: number | undefined;
  private canvas: HTMLCanvasElement | null = null;
  private ctx: CanvasRenderingContext2D | null = null;
  private detached = false;
  private logicalWidth = 0;
  private logicalHeight = 0;
  /** 🖼️ The last framing this session applied; it follows the canvas size, and only that, until the camera moves off it: window chrome that changes over an unchanged canvas never moves the view under the pointer. */
  private framed: { readonly request: Canvas2dFraming; readonly camera: CanvasCamera; readonly width: number; readonly height: number } | null = null;
  private fitted: CanvasCamera | null = null;
  private dpr = 1;
  private viewKey: string | null = null;
  private readonly imageCache = new Map<string, HTMLImageElement>();
  private rasterOwner: string | null = null;
  private readonly heldRasters = new Map<string, string>();
  private readonly rasterAssetsByUrl = new Map<string, string[]>();
  private readonly imageLoads = new Map<string, { image: HTMLImageElement | null; retried: boolean; retry: ReturnType<typeof setTimeout> | null }>();
  private imagePriority: { layers: readonly CanvasLayerRecord[]; sources: ReadonlyMap<string, string> | undefined; x: number; y: number; zoom: number; width: number; height: number; keys: ReadonlySet<string> } | null = null;
  private activeImageDecodes = 0;
  private retiringImageDecodes = 0;
  private readonly patternBounds = new WeakMap<CanvasLayerRecord, ReturnType<typeof canvasContentBoundsV1>>();
  private readonly failedImageSources = new Set<string>();
  private readonly compositeSurfaces:CanvasRenderingContext2D[]=[];
  private readonly originalImages = new Map<string, AbortController>();
  private readonly originalReservations = new Map<AbortController, { pixels: number; image: HTMLImageElement }>();
  private readonly deferredOriginals = new Set<string>();
  private readonly originalCacheKeys = new Map<string, { readonly image: HTMLImageElement; readonly url: string; readonly pixels: number }>();
  private readonly failedOriginals = new Set<string>();
  private panning = false;
  private panStart = { x: 0, y: 0 };
  private panCameraStart = { x: 0, y: 0 };
  private interaction = canvasInteractionV1(undefined);

  private readInteraction() {
    return canvasInteractionV1(this.layersJson(), this.readUtility?.());
  }
  private panButton = -1;
  private travelled = false;
  private pressAt = { x: 0, y: 0 };
  private pendingLeft: { readonly x: number; readonly y: number; readonly modifiers?: CanvasInputModifiers } | null = null;
  private rightDragged = false;
  private secondaryHeld = false;
  /** 🖱️ Per session (= per mounted host and per `dispatch` identity, since `sessionFactory` is memoised
   * on it): the gesture lane every non-pan pointer event goes through. */
  private readonly lane: CanvasPointerGestureLane | null;
  private gestureCounter = 0;
  private scrolledAt = -Infinity;
  /** 🔦️ The layer under an idle pointer, highlighted by the host without asking the app. */
  private hoveredLayerId: string | null = null;
  private idlePointer: readonly [number, number] | null = null;
  private hoverGeometry: string | null = null;
  private pointerHeld = false;
  private lastSample: CanvasPointerSample | null = null;
  private cancelledGestureAwaitingDown = false;
  private gestureGhost: readonly Canvas2dGumballGhostShape[] | null = null;
  private localPath: [number, number][] | null = null;
  private hostDrag: HostDrag | null = null;
  private burst: NudgeBurst | null = null;
  private readonly frame = createFrameCoalescer(() => this.renderFrame());
  private effects: CanvasEffectCache | null = null;
  private rulerPointer: readonly [number, number] | null = null;
  private pending: { readonly shapes: readonly PendingSelectionShape[]; readonly signature: string; readonly timer: ReturnType<typeof setTimeout> } | null = null;

  private readLayersJson: () => string;
  private readonly readUtility?: () => string;
  private camera: CanvasCamera;
  private readonly onCameraChange: (camera: CanvasCamera, origin: "tick" | "gesture") => void;
  private readonly onPointer?: CanvasPointerDispatch;

  private readonly readFraming?: () => Canvas2dFraming | null | undefined;
  private readonly readSelectionMode?: () => MergeMode | undefined;
  private readonly readInsets?: () => Canvas2dFrameInsets | undefined;
  private readonly readRasterSourcesJson?: () => string | null | undefined;
  private readonly onPick?: (args: Record<string, unknown>) => void | Promise<unknown>;
  private readonly originalPort?: CanvasOriginalPort;
  private readonly onDrag?: (action: string, args: Record<string, unknown>) => void | Promise<unknown>;
  constructor(
    readLayersJson: () => string,
    camera: CanvasCamera,
    onCameraChange: (camera: CanvasCamera, origin: "tick" | "gesture") => void,
    onPointer?: CanvasPointerDispatch,
    readFraming?: () => Canvas2dFraming | null | undefined,
    readSelectionMode?: () => MergeMode | undefined,
    readInsets?: () => Canvas2dFrameInsets | undefined,
    originalPort?: CanvasOriginalPort,
    readRasterSourcesJson?: () => string | null | undefined,
    onPick?: (args: Record<string, unknown>) => void | Promise<unknown>,
    gestureRoot?: object,
    readUtility?: () => string,
    onDrag?: (action: string, args: Record<string, unknown>) => void | Promise<unknown>,
    private readonly onPhysicalPress?: CanvasPhysicalPressV1,
  ) {
    this.onDrag = onDrag;
    this.originalPort = originalPort;
    this.onPick = onPick;
    this.readFraming = readFraming;
    this.readSelectionMode = readSelectionMode;
    this.readInsets = readInsets;
    this.readRasterSourcesJson = readRasterSourcesJson;
    this.readLayersJson = readLayersJson;
    this.readUtility = readUtility;
    this.camera = camera;
    this.onCameraChange = onCameraChange;
    this.onPointer = onPointer;
    this.lane = onPointer ? createCanvasPointerGestureLane(onPointer, () => ({ width: this.logicalWidth, height: this.logicalHeight }), () => keepsGesturePathV1(this.interaction.utility)) : null;
    if (this.lane) registerGestureLaneV1(gestureRoot ?? this, this.lane);
  }

  /** 🖱️ The lane's own census, for laws and probes. */
  gestureLane(): CanvasPointerGestureLane | null {
    return this.lane;
  }

  /** 👻️ Sets (or with `null` clears) the gumball gesture feedback and repaints in the next animation frame, with no app turn in between; the pointer events of one frame cost one paint. */
  setGestureGhost(shapes: readonly Canvas2dGumballGhostShape[] | null): void {
    this.gestureGhost = shapes;
    if (shapes === null) this.frame.flush();
    else this.frame.request();
  }

  /** 🧲️ Paints a pending preview frame now (laws, probes). */
  flushFrame(): void {
    this.frame.flush();
  }

  /** 🎯️ Marks `ids` pending in layer space and paints them in the next frame; the app's own selection overlay (or the time-to-live) takes them away. */
  showPendingSelection(ids: readonly string[]): void {
    this.clearPendingSelection();
    if (ids.length === 0) return;
    const timer = setTimeout(() => this.clearPendingSelection(true), PENDING_SELECTION_TTL_MS);
    this.pending = { shapes: pendingSelectionShapes(this.parseLayers(), ids), signature: this.overlaySignature(), timer };
    this.frame.request();
  }

  private clearPendingSelection(repaint = false): void {
    if (!this.pending) return;
    clearTimeout(this.pending.timer);
    this.pending = null;
    if (repaint) this.frame.request();
  }

  private overlaySignature(): string {
    return this.parseLayers().filter((layer) => (layer as { readonly overlay?: boolean }).overlay === true).map((layer) => layer.id ?? "").join("|");
  }

  private worldOf(x: number, y: number): LocalPoint {
    const world = screenToWorldLogical(x, y, this.camera, this.logicalWidth, this.logicalHeight);
    return [world.x, world.y];
  }

  /** 👆️ Sends the host's own selection for a click on a canvas that selects on click, `false` on any other canvas. */
  private selectOnClick(x: number, y: number, modifiers?: CanvasInputModifiers): boolean {
    const args = pickSelectArgs(this.parseLayers(), this.worldOf(x, y), LOCAL_PICK_TOLERANCE_PX / (this.camera.zoom || 1), this.clickMerge(modifiers));
    if (args) void this.onPick?.(args);
    return args !== null;
  }

  private clickMerge(modifiers?: CanvasInputModifiers): MergeMode {
    const shift = modifiers?.shift === true;
    const control = modifiers?.ctrl === true || modifiers?.meta === true;
    return shift && control ? "invertive" : shift ? "additive" : control ? "subtractive" : (this.readSelectionMode?.() ?? "replace");
  }

  /** ✊️ Turns a press that travelled into the host's own drag, `false` when the canvas pans with it. Pressing a target moves it (with the rest of the selection when it is already part of it), selecting it first; empty canvas, or a held modifier, opens the marquee. One finger on empty canvas pans and opens the marquee only while selections add up. */
  private beginHostDrag(press: { readonly x: number; readonly y: number; readonly modifiers?: CanvasInputModifiers }): boolean {
    const layers = this.parseLayers();
    if (!picksOnClick(layers)) return false;
    const held = press.modifiers?.shift === true || press.modifiers?.ctrl === true || press.modifiers?.meta === true;
    const action = this.interaction.pickDrag;
    const from = this.worldOf(press.x, press.y);
    const hit = action !== null && !held ? hitLayerAt(layers, from, LOCAL_PICK_TOLERANCE_PX / (this.camera.zoom || 1)) : null;
    if (action !== null && hit !== null) {
      const target = pickTargetId(layers, hit);
      const selected = canvasSelectedIdsV1(layers);
      const ids = selected.has(target) ? [...selected] : [target];
      if (!selected.has(target)) {
        const args = pickArgs(layers, [hit], "replace");
        if (args) void this.onPick?.(args);
        this.showPendingSelection([hit]);
      }
      this.hostDrag = { kind: "move", action, ids, from, press: [press.x, press.y], bodies: this.bodiesOf(layers, ids) };
      return true;
    }
    const mode = this.readSelectionMode?.();
    const adds = held || (mode !== undefined && mode !== "replace");
    if (this.interaction.localDrag === null || (!adds && (this.interaction.leftDragPans || press.modifiers?.pointerType === "touch"))) return false;
    this.hostDrag = { kind: "region", modifiers: press.modifiers };
    this.localPath = [[press.x, press.y]];
    this.travelled = true;
    return true;
  }

  private moveHostDrag(drag: HostDrag, x: number, y: number): void {
    if (drag.kind === "region") {
      this.localPath?.push([x, y]);
      this.frame.request();
      return;
    }
    this.showMoved(drag.bodies, x - drag.press[0], y - drag.press[1]);
  }

  private bodiesOf(layers: readonly CanvasLayerRecord[], ids: readonly string[]): readonly MovedBody[] {
    return layers.flatMap((layer) => {
      const at = layer.id !== undefined && ids.includes(pickTargetId(layers, layer.id)) ? center(layer) : null;
      return at ? [{ at, radius: Math.max(layer.width ?? 0, layer.height ?? 0) / 2 }] : [];
    });
  }

  private showMoved(bodies: readonly MovedBody[], dx: number, dy: number): void {
    const zoom = this.camera.zoom || 1;
    this.setGestureGhost(bodies.flatMap(({ at, radius }): Canvas2dGumballGhostShape[] => {
      const cx = (at[0] - this.camera.x) * zoom + this.logicalWidth / 2;
      const cy = (at[1] - this.camera.y) * zoom + this.logicalHeight / 2;
      return [{ kind: "line", x1: cx, y1: cy, x2: cx + dx, y2: cy + dy, dash: true }, { kind: "ring", cx: cx + dx, cy: cy + dy, r: radius * zoom }];
    }));
  }

  private endHostDrag(drag: HostDrag, x: number, y: number): void {
    const layers = this.parseLayers();
    if (drag.kind === "move") {
      this.dropHostDrag();
      const to = this.worldOf(x, y);
      const dx = to[0] - drag.from[0];
      const dy = to[1] - drag.from[1];
      if (dx !== 0 || dy !== 0) void this.onDrag?.(drag.action, { ids: [...drag.ids], dx, dy });
      return;
    }
    const shape = this.interaction.localDrag ?? "rectangle";
    const path: (readonly [number, number])[] = [...(this.localPath ?? []), [x, y]];
    const first = path[0]!;
    const screen = shape === "lasso" ? path : [first, [x, first[1]] as const, [x, y] as const, [first[0], y] as const];
    const ids = layersInPolygon(layers, screen.map(([px, py]) => this.worldOf(px, py)), x >= first[0]);
    const args = pickArgs(layers, ids, this.clickMerge(drag.modifiers));
    if (args) void this.onPick?.(args);
    this.showPendingSelection(ids);
    this.dropHostDrag();
  }

  /** ⌨️ Takes an arrow key on a canvas that declares `nudge`: the selection's preview moves at once, the edit follows when the burst ends. `false` when the key is not this canvas's. */
  nudgeKeyDown(key: string, large: boolean): boolean {
    const direction = Object.hasOwn(NUDGE_KEYS, key) ? NUDGE_KEYS[key] : undefined;
    const meta = this.readInteraction();
    if (!direction || !meta.nudge || !meta.pickDrag || this.hostDrag) return false;
    const layers = this.parseLayers();
    const ids = [...canvasSelectedIdsV1(layers)];
    if (ids.length === 0) return false;
    const previous = this.burst;
    if (previous && (previous.action !== meta.pickDrag || previous.ids.length !== ids.length
      || previous.ids.some((id, index) => id !== ids[index]))) this.commitNudge();
    const burst = (this.burst ??= { action: meta.pickDrag, ids, bodies: this.bodiesOf(layers, ids), keys: new Set(), dx: 0, dy: 0, timer: null });
    burst.keys.add(key);
    this.scheduleNudgeCommit(burst, LOST_KEY_RELEASE_MS);
    const step = large ? meta.nudge.large : meta.nudge.step;
    burst.dx += direction[0] * step;
    burst.dy += direction[1] * step;
    const zoom = this.camera.zoom || 1;
    this.showMoved(burst.bodies, burst.dx * zoom, burst.dy * zoom);
    return true;
  }

  nudgeKeyUp(key: string): void {
    const burst = this.burst;
    if (burst?.keys.delete(key) && burst.keys.size === 0) this.scheduleNudgeCommit(burst, NUDGE_IDLE_MS);
  }

  private scheduleNudgeCommit(burst: NudgeBurst, delay: number): void {
    if (burst.timer !== null) clearTimeout(burst.timer);
    burst.timer = setTimeout(() => {
      if (this.burst === burst) this.commitNudge();
    }, delay);
  }

  /** 💾️ Sends the burst as one move, off any snapping the app applies to drags. */
  commitNudge(): void {
    const burst = this.dropNudge();
    if (burst && (burst.dx !== 0 || burst.dy !== 0)) void this.onDrag?.(burst.action, { ids: [...burst.ids], dx: burst.dx, dy: burst.dy, free: true });
  }

  private dropNudge(): NudgeBurst | null {
    const burst = this.burst;
    if (!burst) return null;
    this.burst = null;
    if (burst.timer !== null) clearTimeout(burst.timer);
    this.setGestureGhost(null);
    return burst;
  }

  private dropHostDrag(): void {
    this.hostDrag = null;
    this.localPath = null;
    this.gestureGhost = null;
    this.frame.cancel();
    this.renderFrame();
  }

  private previewPick(x: number, y: number): void {
    const hit = hitLayerAt(this.parseLayers(), this.worldOf(x, y), LOCAL_PICK_TOLERANCE_PX / (this.camera.zoom || 1));
    this.showPendingSelection(hit === null ? [] : [hit]);
  }

  private previewRegion(shape: "rectangle" | "lasso", path: readonly (readonly [number, number])[]): void {
    const first = path[0];
    const last = path[path.length - 1];
    if (!first || !last) return;
    if (Math.hypot(last[0] - first[0], last[1] - first[1]) < CANVAS_PAN_DRAG_THRESHOLD_PX && shape === "rectangle") return this.previewPick(last[0], last[1]);
    const screen = shape === "lasso" ? path : [first, [last[0], first[1]] as const, last, [first[0], last[1]] as const];
    const lead = shape === "lasso" ? path.find((point) => Math.abs(point[0] - first[0]) >= CANVAS_PAN_DRAG_THRESHOLD_PX) : last;
    this.showPendingSelection(layersInPolygon(this.parseLayers(), screen.map(([px, py]) => this.worldOf(px, py)), (lead?.[0] ?? first[0]) >= first[0]));
  }

  syncLayersJson(): void {
    if (this.pending && this.pending.signature !== this.overlaySignature()) this.clearPendingSelection(true);
    this.syncFraming();
    this.failedOriginals.clear();
    this.preloadImages();
    if (this.idlePointer) this.hoverLocally(this.idlePointer, false);
    const interaction = this.readInteraction();
    this.syncGeometryWitness(interaction.hoverGeometry);
    const changed = interaction.hoverGeometry !== null && interaction.hoverGeometry !== this.hoverGeometry;
    this.hoverGeometry = interaction.hoverGeometry;
    if (changed && interaction.hover && this.lane && this.idlePointer && this.lastSample
      && !this.detached && !this.pointerHeld && !this.panning && !this.pendingLeft
      && !this.localPath && !this.secondaryHeld && !this.cancelledGestureAwaitingDown && !this.holdsGesture()) {
      this.lastSample = this.sample(this.idlePointer[0], this.idlePointer[1], this.lastSample[2]);
      this.lane.offer(this.lastSample);
    }
    this.renderFrame();
  }

  private layersJson(): string {
    return this.readLayersJson();
  }

  private syncGeometryWitness(value: string | null): void {
    const surface = this.canvas?.closest("[data-drawing-surface]");
    if (value === null) surface?.removeAttribute("data-canvas-hover-geometry");
    else surface?.setAttribute("data-canvas-hover-geometry", value);
  }

  async attachCanvas(canvas: HTMLCanvasElement, logicalW: number, logicalH: number, dpr: number): Promise<unknown> {
    this.detached = false;
    this.canvas = canvas;
    this.syncGeometryWitness(this.readInteraction().hoverGeometry);
    this.ctx = canvas.getContext("2d");
    this.logicalWidth = logicalW;
    this.logicalHeight = logicalH;
    this.dpr = dpr;
    this.syncFraming();
    this.preloadImages();
    this.renderFrame();
    return undefined;
  }

  detachGpu(): void {
    this.commitNudge();
    this.detached = true;
    this.pointerHeld = false;
    this.idlePointer = null;
    this.hoveredLayerId = null;
    this.lastSample = null;
    this.hoverGeometry = null;
    this.syncGeometryWitness(null);
    this.canvas = null;
    this.ctx = null;
    this.frame.cancel();
    this.effects?.clear();
    this.effects = null;
    this.compositeSurfaces.length = 0;
    this.clearPendingSelection();
    for (const key of this.imageLoads.keys()) this.cancelImageLoad(key);
    this.imageCache.clear();
    this.imagePriority = null;
    this.heldRasters.clear();
    this.rasterAssetsByUrl.clear();
    this.rasterOwner = null;
    this.failedImageSources.clear();
    this.disposeOriginals();
    this.parsedLayers = null;
    this.parsedRasterSources = null;
    this.textFontWait = null;
  }

  setSize(width: number, height: number, dpr: number): void {
    this.logicalWidth = width;
    this.logicalHeight = height;
    this.dpr = dpr;
    this.syncFraming();
  }

  /** 📂️ Names the window this session draws, which remembers the drawing it showed last, also across a new session. */
  followDrawings(viewKey: string): void {
    this.viewKey = viewKey;
  }

  /** 📂️ Frames the artboard and content of a drawing other than the one this window showed last. The layers name their drawing themselves, so it does not matter when they arrive. */
  private openedFraming(revision: number): Canvas2dFraming | null {
    if (this.viewKey === null || !this.logicalWidth || !this.logicalHeight) return null;
    const layers = this.parseLayers();
    const drawing = (layers.find((layer) => layer.id === "meta:utility") as { readonly document?: string } | undefined)?.document;
    if (drawing === undefined) return null;
    const last = shownDrawings.get(this.viewKey);
    shownDrawings.set(this.viewKey, drawing);
    const bounds = last === undefined || last === drawing ? null : canvasContentBoundsV1(layers);
    return bounds && { revision, bounds: [...bounds], padding: CANVAS_FIT_PADDING_PX };
  }

  private syncFraming(): void {
    const live = this.readFraming?.();
    const kept = canvasInteractionV1(this.layersJson()).keepsView;
    const switched = kept !== null && this.viewKey !== null && (shownKept.get(this.viewKey) ?? kept) !== kept;
    if (kept !== null && this.viewKey !== null && (!switched || !live)) shownKept.set(this.viewKey, kept);
    let fresh = live && live.revision !== this.framed?.request.revision ? live : null;
    if (fresh) {
      const layers = this.parseLayers();
      if (layers.some((layer) => layer.role === "meta" && layer.textFraming === true)) {
        if (!this.ctx) return;
        const canvas = this.canvas, json = this.layersJson(), revision = fresh.revision;
        const fonts = canvas?.ownerDocument?.fonts;
        if (fonts && this.textFontWait !== json) {
          const pending = layers.filter((layer) => layer.text?.content).map((layer) => ({ font: `${layer.text!.size ?? 14}px "${layer.text!.fontFamily}"`, content: layer.text!.content! })).filter(({font, content}) => !fonts.check(font, content));
          if (pending.length) {
            this.textFontWait = json;
            void Promise.all(pending.map(({font, content}) => fonts.load(font, content))).then(() => {
              if (this.canvas !== canvas || this.layersJson() !== json || this.readFraming?.()?.revision !== revision || !this.framed || !sameCanvasCamera(this.camera, this.framed.camera)) return;
              this.framed = null;
              this.syncFraming();
              this.renderFrame();
            }).catch(() => undefined);
          }
        }
        fresh = { ...fresh, bounds: canvasTextFramingV1(layers, this.ctx, fresh.bounds) };
      }
    }
    const resized = this.framed !== null && (this.framed.width !== this.logicalWidth || this.framed.height !== this.logicalHeight);
    const opened = this.openedFraming(live?.revision ?? this.framed?.request.revision ?? 0);
    const request = fresh ?? opened ?? (resized && sameCanvasCamera(this.camera, this.framed!.camera) ? this.framed!.request : null);
    const camera = request && fitCanvasFrame(request, this.logicalWidth, this.logicalHeight, this.readInsets?.());
    if (!request || !camera) return;
    const publish = switched || this.framed === null || !sameCanvasCamera(camera, this.camera);
    this.framed = { request, camera, width: this.logicalWidth, height: this.logicalHeight };
    if (!publish) return;
    this.camera = camera;
    if (switched) {
      shownKept.set(this.viewKey!, kept);
      this.fitted = camera;
    }
    this.onCameraChange(camera, switched ? "gesture" : "tick");
  }

  updateCamera(camera: CanvasCamera): void {
    this.camera = camera;
  }

  private textFontWait: string | null = null;
  private readonly effectContentBounds = createRetainedCanvasContentBox();
  private imagePaintRevision = 0;
  private parsedLayers: { readonly json: string; readonly layers: CanvasLayerRecord[]; readonly originals: CanvasLayerRecord[] } | null = null;
  private parsedRasterSources: { readonly json: string; readonly sources: ReadonlyMap<string, string> } | null = null;

  /** 🐢️ The layers parsed once per `layersJson` string: a camera gesture repaints on every frame and must not parse the scene again. */
  private parseLayers(): CanvasLayerRecord[] {
    const json = this.layersJson();
    if (this.parsedLayers?.json === json) return this.parsedLayers.layers;
    const layers = canvas2dLayerRecords(json) as CanvasLayerRecord[];
    this.parsedLayers = { json, layers, originals: layers.filter(layer => !!layer.documentOriginal) };
    return layers;
  }

  private originalLayers(): readonly CanvasLayerRecord[] {
    this.parseLayers();
    return this.parsedLayers!.originals;
  }

  private rasterSources(): ReadonlyMap<string, string> | undefined {
    const json = this.readRasterSourcesJson?.();
    if (!json) {
      this.parsedRasterSources = null;
      return;
    }
    if (this.parsedRasterSources?.json === json) return this.parsedRasterSources.sources;
    const sources = new Map<string, string>();
    try {
      const rows: unknown = JSON.parse(json);
      if (Array.isArray(rows)) {
        for (const row of rows) {
          if (!Array.isArray(row) || row.length !== 2 || typeof row[0] !== "string" || !row[0]
            || typeof row[1] !== "string" || !row[1] || sources.has(row[0])) {
            sources.clear();
            break;
          }
          sources.set(row[0], row[1]);
        }
      }
    } catch {}
    this.parsedRasterSources = { json, sources };
    return sources;
  }

  private cancelImageLoad(key: string): void {
    const load = this.imageLoads.get(key);
    if (!load) return;
    this.imageLoads.delete(key);
    if (load.retry !== null) clearTimeout(load.retry);
    const image = load.image;
    if (image) {
      load.image = null;
      this.activeImageDecodes--;
      this.retiringImageDecodes++;
      image.removeAttribute("src");
    }
  }

  private priorityImageSources(): ReadonlySet<string> {
    const layers = this.parseLayers(), sources = this.rasterSources();
    const { x, y, zoom } = this.camera, width = this.logicalWidth, height = this.logicalHeight;
    const cached = this.imagePriority;
    if (cached && cached.layers === layers && cached.sources === sources && cached.x === x && cached.y === y && cached.zoom === zoom && cached.width === width && cached.height === height) return cached.keys;
    const keys = new Set<string>();
    for (const layer of layers) {
      if (layer.visible === false || layer.role === "meta" || invisibleNormalScope(layer)) continue;
      const source = layer.image?.assetId !== undefined || layer.image?.src
        ? canvasImageSource(layer, sources)
        : layer.kind === "image" ? layer.dataUrl : undefined;
      if (source && this.onScreen(layer)) keys.add(source);
      if (!sources) continue;
      const fill = layer.fill, stroke = layer.stroke?.paint;
      const fillTile = fill?.kind === "pattern" && fill.opacity !== 0 && fill.asset !== undefined ? sources.get(fill.asset) : undefined;
      const strokeTile = stroke?.kind === "pattern" && stroke.opacity !== 0 && stroke.asset !== undefined ? sources.get(stroke.asset) : undefined;
      if ((!fillTile && !strokeTile) || !this.patternOnScreen(layer)) continue;
      if (fillTile) keys.add(fillTile);
      if (strokeTile) keys.add(strokeTile);
    }
    this.imagePriority = { layers, sources, x, y, zoom, width, height, keys };
    return keys;
  }

  private startImageDecodes(onlyOnViewportChange = false): void {
    if (this.detached || this.imageLoads.size <= this.activeImageDecodes) return;
    const previous = this.imagePriority;
    const priority = this.priorityImageSources();
    if (onlyOnViewportChange && this.imagePriority === previous) return;
    const outstanding = this.activeImageDecodes + this.retiringImageDecodes;
    const free = MAX_OUTSTANDING_IMAGE_DECODES - outstanding;
    if (free <= 0) return;
    let available = Math.min(free, MAX_ACTIVE_IMAGE_DECODES - this.activeImageDecodes);
    if (this.activeImageDecodes > 0 && available < free) {
      let waiting = 0;
      for (const key of priority) {
        const load = this.imageLoads.get(key);
        if (load && !load.image && load.retry === null) waiting++;
      }
      const requested = Math.min(waiting, free);
      if (available < requested) for (const [key, load] of this.imageLoads) {
        if (!load.image || priority.has(key)) continue;
        this.cancelImageLoad(key);
        this.imageLoads.set(key, load);
        if (++available === requested) break;
      }
    }
    if (available === 0) return;
    for (const urgent of [true, false]) for (const [key, load] of this.imageLoads) {
      if (priority.has(key) !== urgent || load.image || load.retry !== null) continue;
      const image = new Image();
      image.decoding = "async";
      load.image = image;
      this.activeImageDecodes++;
      const finish = (decoded: boolean) => {
        if (load.image !== image) {
          this.retiringImageDecodes--;
          this.startImageDecodes();
          return;
        }
        load.image = null;
        this.activeImageDecodes--;
        if (!decoded && !load.retried) {
          load.retried = true;
          load.retry = setTimeout(() => {
            if (this.imageLoads.get(key) !== load) return;
            load.retry = null;
            this.startImageDecodes();
          }, IMAGE_DECODE_RETRY_MS);
        } else {
          this.imageLoads.delete(key);
          if (decoded) {
            this.imageCache.set(key, image);
            this.imagePaintRevision++;
            this.acceptRasterDecode(key);
          } else this.failedImageSources.add(key);
          if (this.canvas) this.frame.request();
        }
        this.startImageDecodes();
      };
      try {
        image.src = key;
        void image.decode().then(() => finish(true), () => finish(false));
      } catch {
        queueMicrotask(() => finish(false));
      }
      if (--available === 0) return;
    }
  }

  /** 🧹️ Abandons every original read and releases every decoded original. */
  disposeOriginals(): void {
    for (const key of [...this.originalImages.keys(), ...this.originalCacheKeys.keys()]) this.releaseOriginal(key);
    this.failedOriginals.clear();
    this.deferredOriginals.clear();
  }

  private releaseOriginal(key: string): void {
    const loading = this.originalImages.get(key);
    loading?.abort();
    if (loading) this.originalReservations.get(loading)?.image.removeAttribute?.("src");
    this.originalImages.delete(key);
    const held = this.originalCacheKeys.get(key);
    if (!held) return;
    this.originalCacheKeys.delete(key);
    this.deferredOriginals.clear();
    this.imagePaintRevision++;
    held.image.removeAttribute?.("src");
    URL.revokeObjectURL(held.url);
  }

  private originalKey(selector: CanvasOriginalSelector): string {
    return `${selector.hash} ${selector.linkId}`;
  }

  private displayedImageSize(layer: CanvasLayerRecord): readonly [number, number] {
    const structured = layer.image?.assetId !== undefined || !!layer.image?.src;
    const [width, height] = structured
      ? canvasImageSizeV1(layer)
      : [layer.width ?? layer.base?.width ?? 64, layer.height ?? layer.base?.height ?? 64];
    const [a = 1, b = 0, c = 0, d = 1] = (structured ? layer.transform : undefined) ?? [];
    const scale = Math.abs(this.camera.zoom || 1) * this.dpr;
    return [Math.abs(width) * Math.hypot(a, b) * scale, Math.abs(height) * Math.hypot(c, d) * scale];
  }

  /** 🔭️ How many pixels of the whole picture the screen shows along its longer side. */
  private neededSide(layer: CanvasLayerRecord): number {
    const [across, down] = this.displayedImageSize(layer);
    const window = layer.image?.originalWindow ?? layer.image?.crop;
    return Math.max(across / (window?.[2] ?? 1), down / (window?.[3] ?? 1));
  }

  /** 📷️ The held original that shows `layer` best: the full one, else the working preview. */
  private originalFor(layer: CanvasLayerRecord): HTMLImageElement | undefined {
    if (!layer.documentOriginal) return undefined;
    const key = this.originalKey(layer.documentOriginal);
    return (this.originalCacheKeys.get(`${key} full`) ?? this.originalCacheKeys.get(`${key} preview`))?.image;
  }

  /** 🔎️ Whether the screen shows `layer` with more pixels than its bounded preview holds, or it has no preview. */
  private outgrowsPreview(layer: CanvasLayerRecord): boolean {
    const source = canvasImageSource(layer, this.rasterSources()) ?? (layer.kind === "image" ? layer.dataUrl : undefined);
    if (!source) return true;
    const preview = this.imageCache.get(source);
    if (!isDecodedImage(preview)) return this.failedImageSources.has(source);
    const [width, height] = this.displayedImageSize(layer);
    const crop = layer.image?.crop;
    return width > preview.naturalWidth * (crop?.[2] ?? 1) || height > preview.naturalHeight * (crop?.[3] ?? 1);
  }

  private onScreen(layer: CanvasLayerRecord): boolean {
    return layer.viewportAnchored === true || this.boundsOnScreen(canvasImageBoundsV1(layer));
  }

  private patternOnScreen(layer: CanvasLayerRecord): boolean {
    if (layer.viewportAnchored) return true;
    let bounds = this.patternBounds.get(layer);
    if (bounds === undefined) {
      bounds = this.effectContentBounds([layer]) ?? canvasContentBoundsV1([layer]);
      if (bounds && !bounds.every(Number.isFinite)) bounds = null;
      this.patternBounds.set(layer, bounds);
    }
    return this.boundsOnScreen(bounds);
  }

  private boundsOnScreen(bounds: ReturnType<typeof canvasContentBoundsV1>): boolean {
    if (!bounds) return true;
    const [left, top, right, bottom] = bounds;
    const zoom = Math.abs(this.camera.zoom || 1);
    const halfWidth = this.logicalWidth / 2 / zoom, halfHeight = this.logicalHeight / 2 / zoom;
    return right >= this.camera.x - halfWidth && left <= this.camera.x + halfWidth
      && bottom >= this.camera.y - halfHeight && top <= this.camera.y + halfHeight;
  }

  /** 📷️ Keeps the originals of the pictures on screen: reads those the zoom asks for and releases those that left the scene. */
  private syncOriginals(layers: readonly CanvasLayerRecord[]): void {
    const port = this.originalPort;
    if (!port || this.detached) return;
    const shown = new Set<string>();
    const wanted = new Map<string, CanvasOriginalSelector>();
    const interim = new Set<string>();
    for (const layer of layers) {
      const selector = layer.documentOriginal;
      if (!selector || layer.visible === false || !this.onScreen(layer)) continue;
      const key = this.originalKey(selector), preview = key + " preview", full = key + " full";
      shown.add(preview).add(full);
      if (this.originalCacheKeys.has(full) || !this.outgrowsPreview(layer)) continue;
      const {linkId, hash} = selector;
      if (this.neededSide(layer) > ORIGINAL_PREVIEW_SIDE && !this.failedOriginals.has(full)) {
        wanted.set(full, { linkId, hash });
        interim.add(preview);
      } else wanted.set(preview, { linkId, hash, side: ORIGINAL_PREVIEW_SIDE });
    }
    for (const key of this.failedOriginals) if (!shown.has(key)) this.failedOriginals.delete(key);
    for (const key of this.originalImages.keys()) {
      if (!wanted.has(key) && !interim.has(key)) this.releaseOriginal(key);
    }
    for (const key of this.originalCacheKeys.keys()) {
      if (!shown.has(key)) this.releaseOriginal(key);
    }
    for (const key of this.deferredOriginals) if (!wanted.has(key)) this.deferredOriginals.delete(key);
    let occupied = this.originalImages.size;
    for (const load of this.originalReservations.keys()) if (load.signal.aborted) occupied++;
    for (const [key, selector] of wanted) {
      if (occupied >= MAX_ACTIVE_ORIGINAL_LOADS) return;
      if (this.originalImages.has(key) || this.originalCacheKeys.has(key) || this.failedOriginals.has(key) || this.deferredOriginals.has(key) || !port.isCurrent()) continue;
      occupied++;
      void this.loadOriginal(port, key, selector);
    }
  }

  private async loadOriginal(port: CanvasOriginalPort, key: string, selector: CanvasOriginalSelector): Promise<void> {
    const load = new AbortController();
    this.originalImages.set(key, load);
    let url: string | undefined;
    let admitted = false;
    try {
      const bytes = await readCanvasOriginal(port, selector, load.signal);
      if (this.originalImages.get(key) !== load) return;
      const info = canvasOriginalImageInfo(bytes);
      const pixels = info.width * info.height;
      let held = pixels;
      for (const original of this.originalCacheKeys.values()) held += original.pixels;
      for (const reservation of this.originalReservations.values()) held += reservation.pixels;
      if (pixels > MAX_HELD_ORIGINAL_PIXELS) throw Error("canvas-original.pixel-credits");
      const replaces = selector.side === undefined ? this.originalKey(selector) + " preview" : undefined;
      if (held > MAX_HELD_ORIGINAL_PIXELS && replaces) {
        const previous = this.originalCacheKeys.get(replaces);
        if (previous && held - previous.pixels <= MAX_HELD_ORIGINAL_PIXELS) {
          this.releaseOriginal(replaces);
          held -= previous.pixels;
        }
      }
      if (held > MAX_HELD_ORIGINAL_PIXELS) { this.deferredOriginals.add(key); return; }
      url = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: info.mediaType }));
      const image = new Image();
      this.originalReservations.set(load, { pixels, image });
      image.decoding = "async";
      image.src = url;
      await image.decode();
      if (this.originalImages.get(key) !== load) return;
      this.originalCacheKeys.set(key, { image, url, pixels });
      if (replaces) this.releaseOriginal(replaces);
      admitted = true;
      this.imagePaintRevision++;
      url = undefined;
      this.frame.request();
    } catch {
      if (this.originalImages.get(key) === load) this.failedOriginals.add(key);
    } finally {
      if (url !== undefined) URL.revokeObjectURL(url);
      const released = this.originalReservations.delete(load);
      if (released && !admitted) this.deferredOriginals.clear();
      const current = this.originalImages.get(key) === load;
      if (current) this.originalImages.delete(key);
      if (current || released) this.syncOriginals(this.originalLayers());
    }
  }

  private acceptRasterDecode(source: string): void {
    let replaced = false;
    for (const asset of this.rasterAssetsByUrl.get(source) ?? []) {
      const previous = this.heldRasters.get(asset);
      this.heldRasters.set(asset, source);
      if (previous !== undefined && previous !== source) replaced = true;
    }
    if (replaced) this.preloadImages();
  }

  private preloadImages(): void {
    if (this.detached) return;
    const layers = this.parseLayers();
    const rasterSources = this.rasterSources();
    const urls = new Set<string>();
    const referenced = new Set<string>();
    const owner = canvasMetaValueV1<unknown>(this.layersJson(), "rasterOwner");
    const nextOwner = typeof owner === "string" && owner.length ? owner : null;
    if (nextOwner === null || nextOwner !== this.rasterOwner) this.heldRasters.clear();
    this.rasterOwner = nextOwner;
    this.rasterAssetsByUrl.clear();
    for (const layer of layers) {
      if (layer.visible === false || layer.role === "meta" || invisibleNormalScope(layer)) continue;
      const source = layer.image?.assetId !== undefined || layer.image?.src
        ? canvasImageSource(layer, rasterSources)
        : layer.kind === "image" ? layer.dataUrl : undefined;
      if (source) urls.add(source);
      if (layer.image?.assetId !== undefined && rasterSources?.has(layer.image.assetId)) referenced.add(layer.image.assetId);
      for (const paint of [layer.fill, layer.stroke?.paint]) {
        if (paint?.kind !== "pattern" || paint.asset === undefined) continue;
        const tile = rasterSources?.get(paint.asset);
        if (tile) { urls.add(tile); referenced.add(paint.asset); }
      }
    }
    for (const asset of this.heldRasters.keys()) if (!referenced.has(asset)) this.heldRasters.delete(asset);
    if (nextOwner !== null) for (const asset of referenced) {
      const target = rasterSources?.get(asset);
      if (target) {
        const assets = this.rasterAssetsByUrl.get(target);
        if (assets) assets.push(asset);
        else this.rasterAssetsByUrl.set(target, [asset]);
        if (this.imageCache.has(target)) this.heldRasters.set(asset, target);
      }
      const held = this.heldRasters.get(asset);
      if (held && this.imageCache.has(held)) urls.add(held);
      else this.heldRasters.delete(asset);
    }
    for (const key of this.imageCache.keys()) {
      if (!urls.has(key)) { this.imageCache.delete(key); this.imagePaintRevision++; }
    }
    for (const key of this.failedImageSources) {
      if (!urls.has(key)) this.failedImageSources.delete(key);
    }
    for (const key of this.imageLoads.keys()) {
      if (!urls.has(key)) this.cancelImageLoad(key);
    }
    for (const key of urls) {
      if (this.imageCache.has(key) || this.failedImageSources.has(key) || this.imageLoads.has(key)) continue;
      this.imageLoads.set(key, { image: null, retried: false, retry: null });
    }
    this.startImageDecodes();
  }

  renderFrame(): void {
    const ctx = this.ctx;
    const canvas = this.canvas;
    if (!ctx || !canvas) return;
    countRuntime("canvas.frame");
    this.startImageDecodes(true);
    this.syncOriginals(this.originalLayers());
    const deviceWidth = canvas.width;
    const deviceHeight = canvas.height;
    const logicalWidth = this.logicalWidth;
    const logicalHeight = this.logicalHeight;
    const dpr = this.dpr;
    const zoom = this.camera.zoom || 1;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, deviceWidth, deviceHeight);
    const surface = readCanvas2dSurfaceColors();
    ctx.fillStyle = surface.clear;
    ctx.fillRect(0, 0, deviceWidth, deviceHeight);
    const records = this.parseLayers();
    const requestedRasterSources = this.rasterSources();
    let rasterSources = requestedRasterSources;
    if (rasterSources && this.rasterOwner !== null && canvasMetaValueV1<unknown>(this.layersJson(), "rasterOwner") === this.rasterOwner) for (const [asset, held] of this.heldRasters) {
      const target = rasterSources.get(asset);
      if (target && !this.imageCache.has(target) && this.imageCache.has(held)) {
        if (rasterSources === requestedRasterSources) rasterSources = new Map(rasterSources);
        (rasterSources as Map<string, string>).set(asset, held);
      }
    }
    this.interaction = this.readInteraction();
    const system = readCanvasSystemColorsV1(canvas);
    const layers = records.filter((record) => record.role !== "meta").map((record) => (system ? canvasForcedRecordV1(record, system) : record));
    const ring = system ? canvasRgbaCssV1(system.highlight) : LOCAL_DRAG_STROKE;
    const grid = canvasMetaValueV1<CanvasLayerRecord["grid"]>(this.layersJson(), "grid");
    const inks = layers.some((layer) => layer.fill?.ink || layer.stroke?.ink) ? readCanvasInkPalette() : undefined;
    ctx.save();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.translate(logicalWidth * 0.5 - this.camera.x * zoom, logicalHeight * 0.5 - this.camera.y * zoom);
    ctx.scale(zoom, zoom);
    drawInfiniteCanvasGrid(ctx, this.camera, logicalWidth, logicalHeight, zoom, surface.grid);
    if (grid && !grid.above) drawCanvasGridGuideV1(ctx, grid, this.camera, logicalWidth, logicalHeight);
    paintCompositedLayers(ctx,layers,(ctx,layer,index)=>{
      if (layer.segments?.length || layer.text || layer.image?.assetId !== undefined || layer.image?.src) {
        const sharp = layer.image ? this.originalFor(layer) : undefined;
        if (sharp) drawCanvasOriginalV1(ctx, layer, sharp, this.imageCache, dpr, rasterSources, inks);
        else drawSceneNode(ctx, layer, this.imageCache, dpr, rasterSources, inks);
        if (grid && grid.above === layer.id) drawCanvasGridGuideV1(ctx, grid, this.camera, logicalWidth, logicalHeight);
        return;
      }
      if (layer.kind === "image" && (layer.dataUrl || layer.documentOriginal)) {
        const bounds = layerBounds(layer);
        const sharp = this.originalFor(layer);
        const image = sharp ?? (layer.dataUrl ? this.imageCache.get(layer.dataUrl) : undefined);
        if (bounds && isDecodedImage(image)) {
          if (!layer.rotation) ctx.drawImage(image, bounds.x, bounds.y, bounds.width, bounds.height);
          else {
            ctx.save();
            ctx.translate(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
            ctx.rotate(layer.rotation);
            ctx.drawImage(image, -bounds.width / 2, -bounds.height / 2, bounds.width, bounds.height);
            ctx.restore();
          }
        }
        return;
      }
      if (layer.kind === "polyline" && layer.points?.length) {
        const seams = layer.seams ?? [];
        for (let segment = 0; segment + 1 < layer.points.length; segment += 2) {
          const [x0, y0] = layer.points[segment]!;
          const [x1, y1] = layer.points[segment + 1]!;
          const seamIndex = segment / 2;
          ctx.strokeStyle = layerColorCss(layer, (index * 47) % 360, 0.95);
          ctx.lineWidth = Math.max(1 / zoom, 1);
          ctx.setLineDash(seams[seamIndex] ? [6 / zoom, 4 / zoom] : []);
          ctx.beginPath();
          ctx.moveTo(x0, y0);
          ctx.lineTo(x1, y1);
          ctx.stroke();
        }
        ctx.setLineDash([]);
        return;
      }
      const bounds = layerBounds(layer);
      const label = canvasLayerDisplayLabel(layer);
      const hue = (index * 47) % 360;
      if (layer.kind === "line" || layer.x0 != null) {
        const x0 = layer.x0 ?? layer.x ?? 0;
        const y0 = layer.y0 ?? layer.y ?? 0;
        const x1 = layer.x1 ?? (layer.x ?? 0) + (layer.width ?? 0);
        const y1 = layer.y1 ?? (layer.y ?? 0) + (layer.height ?? 0);
        const isWire = layer.role === "wire";
        ctx.strokeStyle = layerColorCss(layer, hue, 0.9);
        ctx.lineWidth = Math.max((isWire ? 1.25 : 2) / zoom, 1 / zoom);
        ctx.setLineDash(isWire ? [6 / zoom, 4 / zoom] : []);
        ctx.beginPath();
        ctx.moveTo(x0, y0);
        ctx.lineTo(x1, y1);
        ctx.stroke();
        ctx.setLineDash([]);
        return;
      }
      if (bounds) {
        drawBoundsLayer(ctx, layer, bounds, label, hue, zoom);
      } else {
        ctx.fillStyle = "rgba(226, 232, 240, 0.75)";
        ctx.font = `${12 / zoom}px ui-monospace, monospace`;
        ctx.fillText(label, -logicalWidth / 2 + 16, -logicalHeight / 2 + 20 + index * 18);
      }
    },(depth,width,height)=>{
      let target:CanvasRenderingContext2D|undefined=this.compositeSurfaces[depth];
      if(!target) {
        const buffer=canvas.ownerDocument.createElement("canvas");
        target=buffer.getContext("2d")??undefined;
        if(!target) throw new Error("Canvas compositing surface is unavailable");
        this.compositeSurfaces[depth]=target;
      }
      if(target.canvas.width!==width) target.canvas.width=width;
      if(target.canvas.height!==height) target.canvas.height=height;
      return target;
    },{cache:this.effects??=new CanvasEffectCache(()=>{
      const target=canvas.ownerDocument.createElement("canvas").getContext("2d");
      if(!target) throw new Error("Canvas compositing surface is unavailable");
      return target;
    },()=>this.frame.request()),contentBounds:this.effectContentBounds,draft:this.interaction.running || this.interaction.effectDraft,stamp:`${this.imagePaintRevision}:${system?1:0}:${inks?JSON.stringify(inks):""}`});
    if (this.hoveredLayerId !== null) {
      ctx.save();
      ctx.globalAlpha = 0.5;
      drawPendingSelection(ctx, pendingSelectionShapes(layers, [this.hoveredLayerId]), zoom, ring);
      ctx.restore();
    }
    if (this.pending) drawPendingSelection(ctx, this.pending.shapes, zoom, ring);
    if (layers.length === 0) {
      ctx.fillStyle = "rgba(148, 163, 184, 0.7)";
      ctx.font = `${12 / zoom}px ui-monospace, monospace`;
      ctx.fillText("Empty canvas", -36, 0);
    }
    ctx.restore();
    if (this.gestureGhost) {
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawGumballGhost(ctx, this.gestureGhost, system ? ring : getComputedStyle(canvas).getPropertyValue("--warning-border").trim() || "#f59e0b");
      ctx.restore();
    }
    if (this.localPath && this.interaction.localDrag && this.travelled) {
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawLocalDrag(ctx, this.interaction.localDrag, localDragPath(this.interaction.localDrag, this.localPath), ring, system ? "transparent" : LOCAL_DRAG_FILL);
      ctx.restore();
    }
    if (this.interaction.rulers) {
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawCanvasRulersV1(ctx, this.camera, logicalWidth, logicalHeight, this.readInsets?.() ?? { top: 0, left: 0 }, { fill: surface.clear, ink: system ? canvasRgbaCssV1(system.ink) : "rgba(128, 128, 128, 0.95)" }, this.rulerPointer);
      ctx.restore();
    }
  }

  /** 🧲️ Closes a local drag: the preview goes at once and the path it traced (the release point last) is returned for the one release command; `null` when the press opened no local drag or `release` is `null` (a cancel). */
  private endLocalDrag(release: readonly [number, number] | null): readonly (readonly [number, number])[] | null {
    const path = this.localPath;
    const shape = this.interaction.localDrag;
    this.localPath = null;
    this.frame.cancel();
    const whole = path && shape && release ? localDragPath(shape, [...path, [release[0], release[1]]]) : null;
    if (whole && shape && this.interaction.localSelect) this.previewRegion(shape, shape === "lasso" ? [...path!, [release![0], release![1]]] : whole);
    this.renderFrame();
    return whole;
  }

  /** 📏️ The ruler field of a press or release at `(x, y)`: present only on a canvas that shows rulers, over one of their strips. */
  private rulerExtra(x: number, y: number): { readonly ruler?: "horizontal" | "vertical" } {
    const ruler = this.interaction.rulers ? canvasRulerAtV1(x, y, this.readInsets?.() ?? { top: 0, left: 0 }) : null;
    return ruler ? { ruler } : {};
  }

  /** 📍️ Moves the ruler marker with the pointer, without a round trip to the app. */
  private markRulers(at: readonly [number, number] | null): void {
    this.rulerPointer = this.interaction.rulers ? at : null;
    if (this.interaction.rulers) this.frame.request();
  }

  /** 🧭️ One sample at `(x, y)`, its world position read under the camera the session holds now. */
  private sample(x: number, y: number, modifiers?: CanvasInputModifiers): CanvasPointerSample {
    return pointerSample(x,y,{ ...modifiersForSelectionMode(modifiers,this.readSelectionMode?.()), space: canvasSpaceHeldV1(this.canvas) },screenToWorldLogical(x,y,this.camera,this.logicalWidth,this.logicalHeight), { width: this.logicalWidth, height: this.logicalHeight });
  }

  /** 🖱️ Whether a right drag panned since the last call — the context menu that trails it is swallowed, a plain right click still opens it. */
  consumeRightDragged(): boolean {
    const dragged = this.rightDragged;
    this.rightDragged = false;
    return dragged;
  }

  private beginPan(x: number, y: number, button: number): void {
    this.panning = true;
    this.panButton = button;
    this.panStart = { x, y };
    this.panCameraStart = { x: this.camera.x, y: this.camera.y };
  }

  private beginLane(x: number, y: number, button: number, modifiers?: CanvasInputModifiers): void {
    this.lastSample = this.sample(x,y,modifiers);
    this.pressAt = { x, y };
    this.travelled = false;
    this.gestureCounter += 1;
    const local = button === 0 && this.interaction.localDrag !== null;
    this.localPath = local ? [[x, y]] : null;
    if (button === 0 && this.interaction.localSelect && !local) this.previewPick(x, y);
    this.lane?.begin(this.gestureCounter, this.lastSample, {
      button,
      ...(local ? { local } : {}),
      ...this.rulerExtra(x, y),
      shift: this.lastSample[2].shift ?? false,
      ctrl: this.lastSample[2].ctrl ?? false,
      meta: this.lastSample[2].meta ?? false,
      alt: this.lastSample[2].alt ?? false,
      width: this.logicalWidth,
      height: this.logicalHeight,
      ...(this.lastSample[2].pressure === undefined ? {} : { pressure: this.lastSample[2].pressure }),
      ...(this.lastSample[2].pointerType === undefined ? {} : { pointerType: this.lastSample[2].pointerType }),
    });
  }

  pointerDown(x: number, y: number, pressed: number, _extend: boolean, modifiers?: CanvasInputModifiers, pointerId?: number): void {
    this.idlePointer = null;
    this.pointerHeld = true;
    this.hoverLocally(null);
    const button = pointerPressButtonV1({ button: pressed, ctrlKey: modifiers?.ctrl });
    this.primaryPointerId = button === 0 ? pointerId : undefined;
    this.cancelledGestureAwaitingDown = false;
    this.rightDragged = false;
    this.pendingLeft = null;
    this.secondaryHeld = false;
    if (this.hostDrag) this.dropHostDrag();
    this.commitNudge();
    this.interaction = this.readInteraction();
    const rightPans = button === 2 && this.interaction.rightDragPans;
    if (button === 1 || rightPans || this.interaction.utility === "transformMove" || (button === 0 && canvasSpaceHeldV1(this.canvas))) {
      this.beginPan(x, y, button);
      return;
    }
    if (button === 2 && !this.takesSecondaryPresses()) {
      this.secondaryHeld = true;
      return;
    }
    const held = modifiersForSelectionMode(modifiers, this.readSelectionMode?.());
    if (button === 0 && (picksOnClick(this.parseLayers()) || (this.interaction.leftDragPans && !(held.shift || held.ctrl || held.meta)))) {
      this.pendingLeft = { x, y, modifiers };
      return;
    }
    this.beginLane(x, y, button, modifiers);
  }

  pointerMove(x: number, y: number, modifiers?: CanvasInputModifiers): void {
    this.markRulers([x, y]);
    if (this.pendingLeft) {
      if (Math.hypot(x - this.pendingLeft.x, y - this.pendingLeft.y) < CANVAS_PAN_DRAG_THRESHOLD_PX) return;
      const press = this.pendingLeft;
      this.pendingLeft = null;
      if (!this.beginHostDrag(press)) this.beginPan(press.x, press.y, 0);
    }
    if (this.hostDrag) {
      this.moveHostDrag(this.hostDrag, x, y);
      return;
    }
    if (this.panning) {
      if (this.panButton === 2 && Math.hypot(x - this.panStart.x, y - this.panStart.y) >= CANVAS_PAN_DRAG_THRESHOLD_PX) this.rightDragged = true;
      const zoom = this.camera.zoom || 1;
      const next = {
        ...this.camera,
        x: this.panCameraStart.x - (x - this.panStart.x) / zoom,
        y: this.panCameraStart.y - (y - this.panStart.y) / zoom,
      };
      this.camera = next;
      this.onCameraChange(next, "gesture");
      return;
    }
    if (this.cancelledGestureAwaitingDown) return;
    this.lastSample = this.sample(x,y,modifiers);
    if (Math.hypot(x - this.pressAt.x, y - this.pressAt.y) >= CANVAS_PAN_DRAG_THRESHOLD_PX) this.travelled = true;
    if (this.localPath) {
      this.localPath.push([x, y]);
      this.frame.request();
      return;
    }
    const pressed = this.lane?.activeGesture() != null;
    this.idlePointer = this.pointerHeld || pressed ? null : [x, y];
    if (this.idlePointer) this.hoverGeometry = this.readInteraction().hoverGeometry;
    this.hoverLocally(this.idlePointer);
    if (pressed || this.wantsHover()) this.lane?.offer(this.lastSample);
  }

  pointerMoveBatch(points: readonly CanvasInputSampleV1[]): boolean {
    const lane = this.lane;
    if (!points.length || !lane || lane.activeGesture() === null || !keepsGesturePathV1(this.interaction.utility)
      || this.panning || this.pendingLeft || this.hostDrag || this.localPath || this.cancelledGestureAwaitingDown) return false;
    const captured = points.map(({ x, y, modifiers }) => {
      if (!this.travelled && Math.hypot(x - this.pressAt.x, y - this.pressAt.y) >= CANVAS_PAN_DRAG_THRESHOLD_PX) this.travelled = true;
      return this.sample(x, y, modifiers);
    });
    this.lastSample = captured[captured.length - 1]!;
    this.markRulers([this.lastSample[0], this.lastSample[1]]);
    this.hoverLocally(null);
    lane.offerBatch(captured);
    return true;
  }

  /** ⌨️ Pressing or releasing a modifier during a held gesture re-offers the last sample, so a preview that depends on it follows without pointer travel. */
  modifiersChanged(modifiers: CanvasInputModifiers): void {
    if (!this.lastSample || this.panning || this.pendingLeft || this.localPath || this.lane?.activeGesture() == null) return;
    this.lastSample = this.sample(this.lastSample[0], this.lastSample[1], { ...this.lastSample[2], ...modifiers });
    this.lane.offer(this.lastSample);
  }

  pointerUp(x: number, y: number, modifiers?: CanvasInputModifiers, pointerId?: number): void {
    const physical = pointerId !== undefined && this.primaryPointerId === pointerId;
    this.primaryPointerId = undefined;
    if (this.finishPointer(x, y, modifiers) && physical) this.onPhysicalPress?.("release", x, y);
  }

  private finishPointer(x: number, y: number, modifiers?: CanvasInputModifiers, sample?: CanvasPointerSample): boolean {
    this.pointerHeld = false;
    if (this.secondaryHeld) {
      this.secondaryHeld = false;
      return false;
    }
    if (this.hostDrag) {
      this.endHostDrag(this.hostDrag, x, y);
      return false;
    }
    if (this.pendingLeft && this.selectOnClick(x, y, this.pendingLeft.modifiers)) {
      this.pendingLeft = null;
      return false;
    }
    if (this.pendingLeft) {
      const press = this.pendingLeft;
      this.pendingLeft = null;
      this.beginLane(press.x, press.y, 0, press.modifiers);
    }
    if (this.panning) {
      this.panning = false;
      return false;
    }
    if (this.cancelledGestureAwaitingDown || (this.lane && this.lane.activeGesture() == null)) return false;
    this.lastSample = sample ?? this.sample(x,y,modifiers);
    const extra: CanvasPointerExtra = {
      shift: this.lastSample[2].shift ?? false,
      ctrl: this.lastSample[2].ctrl ?? false,
      meta: this.lastSample[2].meta ?? false,
      alt: this.lastSample[2].alt ?? false,
      width: this.lastSample[5] ?? this.logicalWidth,
      height: this.lastSample[6] ?? this.logicalHeight,
      ...this.rulerExtra(x, y),
    };
    if (this.lane?.activeGesture() != null) {
      if (this.interaction.releaseAfterMove && !this.travelled) {
        this.lane.drop();
        return false;
      }
      const path = this.endLocalDrag([x, y]);
      const watch = this.travelled && (drawsOnDragV1(this.interaction.utility ?? "") || drawsOnDragV1(this.readInteraction().utility ?? "")) ? lostGesturesV1.watch() : undefined;
      this.lane.end(this.lastSample, { ...extra, release: nextCanvasInputOrderV1(), ...(path ? { local: true, path } : {}), ...(watch ? { watch } : {}) });
      return true;
    }
    if (!this.onPointer) return false;
    void this.onPointer("canvasPointerUp", { x, y, ...extra, cancelled: false });
    return true;
  }

  /** ✋️ The system took the pointer (`pointercancel`, lost capture, the window left): a stroke is released where it stopped, so the drawing is kept, and one undo removes it; a shape and a move are dropped. Either way it is said. The pen's draft stays, and what never
   * travelled, a marquee and a pan end without a word. */
  pointerInterrupted(): void {
    this.primaryPointerId = undefined;
    const sample = this.lastSample, utility = this.interaction.utility ?? "";
    const dragging = sample !== null && sample !== undefined && this.travelled && !this.panning && !this.pendingLeft && this.lane?.activeGesture() != null;
    if (dragging && (utility === "pencil" || utility === "brush" || utility === "eraser")) {
      this.finishPointer(sample[0], sample[1], sample[2], sample);
      this.cancelledGestureAwaitingDown = true;
      lostGesturesV1.interrupted("stroke-interrupted");
      return;
    }
    const moving = dragging && !this.localPath && (utility.startsWith("select") || utility.startsWith("transform"));
    this.pointerCancel();
    if (dragging && utility.startsWith("shape")) lostGesturesV1.interrupted("shape-interrupted");
    else if (moving) lostGesturesV1.interrupted("move-interrupted");
  }

  /** 🖱️ Clears hover feedback without changing an independently held gesture. */
  pointerHoverLeave(): void {
    this.idlePointer = null;
    if (!this.pointerHeld && !this.holdsGesture()) this.lastSample = null;
    this.markRulers(null);
    this.hoverLocally(null);
    if (!this.wantsHover() || this.holdsGesture()) return;
    const leave = () => this.onPointer?.("canvasPointerLeave", {});
    if (this.lane) this.lane.after(leave); else void leave();
  }

  /** 🚫️ Pointer left the canvas / capture lost / browser reclaimed the pointer: ends a pan locally and
   * turns an open gesture into `canvasPointerUp { cancelled: true }`. Outside a gesture this is a no-op —
   * the pre-lane `pointerleave → pointerUp` mapping forged a release here. */
  pointerCancel(): void {
    this.primaryPointerId = undefined;
    this.pointerHeld = false;
    this.idlePointer = null;
    this.markRulers(null);
    this.hoverLocally(null);
    this.pendingLeft = null;
    this.secondaryHeld = false;
    if (this.hostDrag) {
      this.clearPendingSelection();
      this.dropHostDrag();
      return;
    }
    if (this.panning) {
      this.panning = false;
      return;
    }
    const active = this.lane?.activeGesture() != null;
    if (this.localPath) {
      this.endLocalDrag(null);
      this.lane?.drop();
      if (active) this.cancelledGestureAwaitingDown = true;
      return;
    }
    this.lane?.cancel(this.lastSample);
    if (active) this.cancelledGestureAwaitingDown = true;
  }

  /** 🔦️ Highlights the hit layer under `at` when the app leaves hover to the host (`localSelect` or `hover: false`) and selection is armed. */
  private hoverLocally(at: readonly [number, number] | null, repaint = true): void {
    if (at === null) {
      if (this.hoveredLayerId !== null) { this.hoveredLayerId = null; this.frame.request(); }
      return;
    }
    const layers = this.parseLayers();
    const meta = this.readInteraction();
    const local = (meta.localSelect || !meta.hover) && (meta.utility ?? "select").startsWith("select");
    const hit = local ? hitLayerAt(layers, this.worldOf(at[0], at[1]), LOCAL_PICK_TOLERANCE_PX / (this.camera.zoom || 1)) : null;
    if (hit === this.hoveredLayerId) return;
    this.hoveredLayerId = hit;
    if (repaint) this.frame.request();
  }

  /** 🖱️ Whether a secondary press is canvas input: the app asks for it on its meta layer, or its running gesture takes it. */
  private takesSecondaryPresses(): boolean {
    return this.gestureTakesSecondary() || this.readInteraction().secondaryPresses;
  }

  /** 🖱️ Whether the running gesture takes the secondary button, so no menu opens. */
  gestureTakesSecondary(): boolean {
    const meta = this.readInteraction();
    return meta.running && meta.secondaryGesture;
  }

  /** 🎯️ Asks an app that picks for itself to select what lies at (`x`, `y`) before its menu opens; nothing during a gesture. */
  contextPick(x: number, y: number): Promise<unknown> {
    const meta = this.readInteraction();
    if (meta.running || !meta.contextPick) return Promise.resolve();
    return Promise.resolve(this.onPointer?.("canvasPointerDown", { x, y, width: this.logicalWidth, height: this.logicalHeight, shift: false, ctrl: false, meta: false, alt: false, context: true }));
  }

  /** 🖱️ What lies under (`x`, `y`) and what the app shows as selected, for the app's context menu. */
  contextTarget(x: number, y: number): { readonly hits: readonly { readonly domain: string; readonly id: string }[]; readonly selection: readonly { readonly domain: string; readonly ids: readonly string[] }[]; readonly pick?: { readonly domainId: string; readonly granularity: string } } {
    const layers = this.parseLayers();
    const at = this.worldOf(x, y);
    const tolerance = LOCAL_PICK_TOLERANCE_PX / (this.camera.zoom || 1);
    const ids = [...canvasSelectedIdsV1(layers)];
    return { hits: hitLayersAt(layers, at, tolerance).map((id) => ({ domain: "object", id })), selection: ids.length ? [{ domain: "object", ids }] : [], pick: this.holdsGesture() ? undefined : canvasMetaValueV1<CanvasLayerRecord["pick"]>(this.layersJson(), "pick") };
  }

  /** 🔦️ The id the host highlights under the pointer, `null` when none (laws, probes). */
  localHoverId(): string | null {
    return this.hoveredLayerId;
  }

  /** 💤️ Whether a move with nothing pressed reaches the app: an armed utility, a running gesture, or no `hover: false` on the meta layer. */
  private wantsHover(): boolean {
    const meta = this.readInteraction();
    return meta.hover || meta.running || !(meta.utility ?? "select").startsWith("select");
  }

  /** ✏️ Whether a press is under way or the app declares a gesture in progress (`gesture` on its meta layer). */
  holdsGesture(): boolean {
    return this.hostDrag !== null || this.burst !== null || this.lane?.activeGesture() != null || this.readInteraction().running;
  }

  /** 🔁️ Whether the app says Tab has a target (`gestureCycle` on its meta layer). */
  holdsCycle(): boolean {
    return this.readInteraction().cycle;
  }

  /** ⎋️ Cancels the running pointer gesture, `false` when none runs. */
  cancelGesture(): boolean {
    if (this.dropNudge()) return true;
    if (!this.panning && !this.pendingLeft && !this.hostDrag && this.lane?.activeGesture() == null) return false;
    this.pointerCancel();
    return true;
  }

  /** 🧽️ Tells the app to abandon a draft it keeps between clicks: a utility other than selection or transform may hold one. */
  cancelDraft(): void {
    const utility = this.readInteraction().utility ?? "selectDirect";
    if (utility.startsWith("select") || utility.startsWith("transform")) return;
    const [x, y] = this.lastSample ?? [0, 0];
    void this.onPointer?.("canvasPointerUp", { x, y, shift: false, ctrl: false, meta: false, alt: false, width: this.logicalWidth, height: this.logicalHeight, cancelled: true });
  }

  doubleClick(x: number, y: number): void {
    const send = () => this.onPointer?.("canvasDoubleClick", { x, y, width: this.logicalWidth, height: this.logicalHeight });
    if (this.lane) this.lane.after(send); else void send();
    if (this.onPointer) this.onPhysicalPress?.("double", x, y);
  }

  pinch(step: PinchStep): void {
    const next = canvasPinchCamera(this.camera, step, this.logicalWidth, this.logicalHeight);
    this.camera = next;
    this.onCameraChange(next, "gesture");
  }

  wheel(x: number, y: number, deltaY: number, input?: CanvasWheelInputV1): boolean {
    const scrolling = performance.now() - this.scrolledAt < CANVAS_WHEEL_SCROLL_HOLD_MS;
    const intent = input ? canvasWheelIntentV1(input, scrolling) : ({ kind: "notch", deltaY } as const);
    if (intent.kind === "notch" && intent.deltaY === 0) return false;
    const zoom = this.camera.zoom || 1;
    if (intent.kind === "pan") this.scrolledAt = performance.now();
    const next = intent.kind === "pan" ? { ...this.camera, x: this.camera.x + intent.dx / zoom, y: this.camera.y + intent.dy / zoom }
      : intent.kind === "pinch" ? zoomCameraAtScreen(this.camera, x, y, intent.factor, this.logicalWidth, this.logicalHeight)
      : wheelCameraAtScreen(this.camera, x, y, intent.deltaY, this.logicalWidth, this.logicalHeight);
    if (sameCanvasCamera(this.camera, next)) return false;
    this.moveCamera(next);
    return true;
  }

  canFitSelection(): boolean {
    return canvasSelectionBoundsV1(this.parseLayers()) !== null;
  }

  /** 🖼️ Frames the whole drawing, or with `selection` only what the app shows as selected; `false` when there is nothing to frame. */
  fit(scope: "all" | "selection"): boolean {
    const layers = this.parseLayers();
    const bounds = scope === "selection" ? canvasSelectionBoundsV1(layers) : canvasContentBoundsV1(layers);
    const camera = bounds && fitCanvasFrame({ revision: 0, bounds, padding: CANVAS_FIT_PADDING_PX }, this.logicalWidth, this.logicalHeight, this.readInsets?.());
    if (!camera) return false;
    if (scope === "all") this.holdFit(bounds!, camera);
    this.moveCamera(camera);
    return true;
  }

  /** 🪟️ Remembers a fit of the whole drawing: a picture that keeps its view gets it back as its framing, which the session then already holds. */
  private holdFit(bounds: readonly [number, number, number, number], camera: CanvasCamera): void {
    this.fitted = camera;
    const revision = canvasInteractionV1(this.layersJson()).keepsView;
    if (revision !== null) this.framed = { request: { revision, bounds: [...bounds], padding: CANVAS_FIT_PADDING_PX }, camera, width: this.logicalWidth, height: this.logicalHeight };
  }

  /** 🎯️ Whether `camera` is the one the last fit of the whole drawing chose. */
  fittedView(camera: CanvasCamera): boolean {
    return this.fitted !== null && sameCanvasCamera(camera, this.fitted);
  }

  /** 🎥️ Moves the camera as a gesture does: painted at once and published to the app. */
  moveCamera(next: CanvasCamera): void {
    this.camera = next;
    this.onCameraChange(next, "gesture");
  }
}
//#endregion JsonLayersCanvasSession
//#endregion 🔖️Canvas2dHost
