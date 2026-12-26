/** 🖼️ TiledMapHost renderer: the `MapRenderer` that drives the map session, fetches and caches raster and vector tiles and uploads them. */
import { directRouteUrl, publishedPageUrl } from "@semio-tech/framework/assets/published-page";
import { type MapWasmSession } from "../../🪪️WasmSessionLoader/🟦️.tsx";
import { createDemandFrameScheduler } from "@semio-tech/framework/canvas/react-renderer";
import { type MapCamera, type MapFraming, type MapOverlayLayerInfo, type MapRenderMode, MAX_CONCURRENT_TILE_FETCHES, MAX_RASTER_TILE_BYTES_CACHED, MAX_TILE_BYTES, MAX_TILE_MISS_ENTRIES, MAX_VECTOR_TILE_BYTES_CACHED, MAX_VECTOR_TILE_MISS_ENTRIES, parseCameraJson, parseMapOverlayIndex, parseVisibleTilesJson, syncMapInteraction, TILE_REFRESH_DEBOUNCE_MS, type VisibleTileRow } from "../📐️map-parsing/🟦️.ts";
import { serializeMapCanvasThemeJson } from "../🎨️map-theme/🟦️.ts";
import { createBoundedSet, createByteLru, createLeadingTrailingDebounce, readBoundedBody, type LeadingTrailingDebounce } from "../🗃️tile-cache/🟦️.ts";

type TileKind = "raster" | "vector";
type TileRevisions = { raster: number | null; vector: number | null };
type TileRefresh = { revisions: TileRevisions; controller: AbortController; visible: Promise<void> };
const VISIBLE_TILE_RETRY_DELAYS_MS = [250, 1000] as const;
const TILE_FETCH_TIMEOUT_MS = 12_000;
type TileOutcome = "settled" | "failed" | "retry";
type TileReply = { body: ArrayBuffer } | { outcome: TileOutcome };
type TileRequest = { controller: AbortController; reply: Promise<TileReply> };

/** 🚦️ Progress of the visible tiles of the current refresh: how many it has to load, how many are settled and how many of those failed. */
export type MapTileStatus = { readonly total: number; readonly done: number; readonly failed: number };
export const EMPTY_MAP_TILE_STATUS: MapTileStatus = { total: 0, done: 0, failed: 0 };

function waitForTileRetry(delayMs: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const finish = (): void => {
      clearTimeout(timer);
      signal.removeEventListener("abort", finish);
      resolve();
    };
    const timer = setTimeout(finish, delayMs);
    signal.addEventListener("abort", finish, { once: true });
  });
}

/** ✂️ `promise`, or `undefined` as soon as `signal` aborts. */
function untilAborted<T>(promise: Promise<T>, signal: AbortSignal): Promise<T | undefined> {
  return new Promise((resolve, reject) => {
    const abort = (): void => resolve(undefined);
    signal.addEventListener("abort", abort, { once: true });
    void promise.then(resolve, reject).finally(() => signal.removeEventListener("abort", abort));
  });
}

//#region 🔖️TiledMapHost
//#region MapRenderer
export class MapRenderer {
  readonly session: MapWasmSession;
  camera: MapCamera = { x: 0, y: 0, zoom: 1 };
  onTileStatus: ((status: MapTileStatus) => void) | null = null;
  onFrame: (() => void) | null = null;
  private inflight = new Map<string, TileRequest>();
  private tileStatus = EMPTY_MAP_TILE_STATUS;
  private disposed = false;
  private canvasEl: HTMLCanvasElement | null = null;
  private tileCache = createByteLru(MAX_RASTER_TILE_BYTES_CACHED);
  private vectorTileCache = createByteLru(MAX_VECTOR_TILE_BYTES_CACHED);
  private tileMiss = createBoundedSet(MAX_TILE_MISS_ENTRIES);
  private vectorTileMiss = createBoundedSet(MAX_VECTOR_TILE_MISS_ENTRIES);
  private tileUrlTemplate: string;
  private vectorTileUrlTemplate: string;
  private directRaster: boolean;
  private renderMode: MapRenderMode = "vector";
  private overlayLayers: readonly MapOverlayLayerInfo[] = [];
  private tileRefreshDebounce: LeadingTrailingDebounce;
  private activeRefresh: TileRefresh | null = null;
  private lastRefreshRevisions: TileRevisions = { raster: null, vector: null };
  private lastPolledRevisions: TileRevisions = { raster: null, vector: null };
  private lastMapThemeJson = "";
  private logicalWidth = 1;
  private logicalHeight = 1;
  private dpr = 1;
  private scheduler: ReturnType<typeof createDemandFrameScheduler> | null = null;

  constructor(tileUrlTemplate: string, vectorTileUrlTemplate: string, session: MapWasmSession) {
    this.session = session;
    this.tileUrlTemplate = publishedPageUrl(tileUrlTemplate);
    this.vectorTileUrlTemplate = publishedPageUrl(vectorTileUrlTemplate);
    this.directRaster = directRouteUrl(tileUrlTemplate) !== undefined;
    this.tileRefreshDebounce = createLeadingTrailingDebounce(() => void this.refreshTiles(), TILE_REFRESH_DEBOUNCE_MS);
  }

  private applyCanvasPixelSize(lw: number, lh: number, nextDpr: number): void {
    const canvas = this.canvasEl;
    if (!canvas) return;
    const pw = Math.max(1, Math.round(lw * nextDpr));
    const ph = Math.max(1, Math.round(lh * nextDpr));
    if (canvas.width !== pw || canvas.height !== ph) {
      canvas.width = pw;
      canvas.height = ph;
    }
  }

  setRenderMode(mode: MapRenderMode): void {
    if (mode !== this.renderMode) this.cancelRefresh();
    this.renderMode = mode;
    this.session.setRenderMode(mode);
    this.invalidate();
  }

  setVectorStyle(style: string): void {
    this.session.setVectorStyle(style);
    this.invalidate();
  }

  setLayerVisibilityJson(json: string): void {
    this.session.setLayerVisibilityJson(json);
    this.invalidate();
  }

  setLayerStrokeScaleJson(json: string): void {
    this.session.setLayerStrokeScaleJson(json);
    this.invalidate();
  }

  syncInteraction(selectionJson: string, hoverJson: string): void {
    syncMapInteraction(this.session, selectionJson, hoverJson, this.overlayLayers);
    this.invalidate();
  }

  setLodMode(mode: string): void {
    this.cancelRefresh();
    this.session.setLodMode(mode);
    this.tileMiss.clear();
    this.vectorTileMiss.clear();
    this.lastRefreshRevisions = { raster: null, vector: null };
    this.lastPolledRevisions = { raster: null, vector: null };
    this.invalidate();
    this.scheduleRefreshTiles();
  }

  async attach(canvas: HTMLCanvasElement, width: number, height: number, dpr: number, canvas2d = false): Promise<void> {
    this.canvasEl = canvas;
    const lw = Math.max(1, Math.round(width));
    const lh = Math.max(1, Math.round(height));
    const nextDpr = Math.max(1, dpr);
    this.logicalWidth = lw;
    this.logicalHeight = lh;
    this.dpr = nextDpr;
    this.applyCanvasPixelSize(lw, lh, nextDpr);
    if (canvas2d) this.session.attachCanvas2d(canvas, lw, lh, nextDpr);
    else await this.session.attachCanvas(canvas, lw, lh, nextDpr);
  }

  setSize(width: number, height: number, dpr: number): boolean {
    const lw = Math.max(1, Math.round(width));
    const lh = Math.max(1, Math.round(height));
    const nextDpr = Math.max(1, dpr);
    if (!this.canvasEl) return false;
    if (lw === this.logicalWidth && lh === this.logicalHeight && nextDpr === this.dpr) return false;
    this.logicalWidth = lw;
    this.logicalHeight = lh;
    this.dpr = nextDpr;
    this.applyCanvasPixelSize(lw, lh, nextDpr);
    this.session.setSize(lw, lh, nextDpr);
    this.session.reclampCamera();
    const parsed = this.readCameraFromSession();
    if (parsed) this.camera = parsed;
    this.invalidate();
    return true;
  }

  syncDescriptor(json: string): void {
    this.session.syncMapJson(json);
    this.overlayLayers = parseMapOverlayIndex(json).layers;
    this.invalidate();
  }

  readCameraFromSession(): MapCamera | null {
    return parseCameraJson(this.session.cameraJson());
  }

  /** 🖼️ Lets the session resolve a framing request against this window's size; answers the plain camera it now has. */
  frameCameraInSession(framing: MapFraming): MapCamera | null {
    this.session.frameCamera(JSON.stringify(framing));
    const camera = this.readCameraFromSession();
    if (camera) this.camera = camera;
    this.invalidate();
    return camera;
  }

  applyCameraToSession(camera: MapCamera): void {
    this.camera = camera;
    this.session.setCamera(camera.x, camera.y, camera.zoom);
    this.invalidate();
  }

  /** 🪶️ Schedules one paint on the next frame when the scheduler is active. */
  invalidate(): void {
    this.scheduler?.invalidate();
  }

  /** 🪶️ Public wrapper so `TiledMapHost` can drive this from `useCanvasAppearanceSync` (fires on
   * actual theme changes) instead of the old per-frame call inside the render loop. */
  syncTheme(): void {
    this.syncMapThemeFromDocument();
    this.invalidate();
  }

  private visibleRasterRevision(): number | null {
    return this.renderMode === "image" || this.renderMode === "combined" ? this.session.visibleTilesRevision() : null;
  }

  private visibleVectorRevision(): number | null {
    return this.renderMode === "vector" || this.renderMode === "combined" ? this.session.visibleVectorTilesRevision() : null;
  }

  scheduleRefreshTiles(): void {
    if (this.disposed || !this.canvasEl) return;
    this.tileRefreshDebounce.call();
  }

  async refreshTiles(): Promise<void> {
    if (this.disposed || !this.canvasEl) return;
    const revisions = { raster: this.visibleRasterRevision(), vector: this.visibleVectorRevision() };
    const active = this.activeRefresh;
    if (active?.revisions.raster === revisions.raster && active.revisions.vector === revisions.vector) return active.visible;
    this.cancelRefresh();
    this.lastPolledRevisions = revisions;
    if (revisions.raster !== null && revisions.raster !== this.lastRefreshRevisions.raster) {
      this.tileMiss.clear();
      this.lastRefreshRevisions.raster = revisions.raster;
    }
    if (revisions.vector !== null && revisions.vector !== this.lastRefreshRevisions.vector) {
      this.vectorTileMiss.clear();
      this.lastRefreshRevisions.vector = revisions.vector;
    }

    const controller = new AbortController();
    const viewed: [TileKind, VisibleTileRow[]][] = [];
    if (revisions.raster !== null) viewed.push(["raster", parseVisibleTilesJson(this.session.visibleTilesJson())]);
    if (revisions.vector !== null) viewed.push(["vector", parseVisibleTilesJson(this.session.visibleVectorTilesJson())]);
    if (this.inflight.size) this.abortRequests(new Set([...viewed, ...this.prefetchRows(revisions)].flatMap(([kind, rows]) => rows.map((row) => `${kind}:${row.key}`))));
    const pending = viewed.map(([kind, rows]): [TileKind, VisibleTileRow[]] => [kind, this.missingRows(kind, rows)]);
    this.publishTileStatus({ total: pending.reduce((sum, [, rows]) => sum + rows.length, 0), done: 0, failed: 0 });
    const settle = (outcome: TileOutcome): void => {
      if (controller.signal.aborted) return;
      const { total, done, failed } = this.tileStatus;
      this.publishTileStatus({ total, done: done + 1, failed: failed + (outcome === "failed" ? 1 : 0) });
    };
    const tasks = pending.map(([kind, rows]) => this.refreshVisibleRows(kind, rows, controller.signal, settle));
    const visible = Promise.all(tasks).then(() => undefined);
    const refresh = { revisions, controller, visible };
    this.activeRefresh = refresh;
    void visible.then(() => this.prefetchTiles(revisions, controller.signal)).finally(() => {
      if (this.activeRefresh === refresh) this.activeRefresh = null;
    });
    return visible;
  }

  private publishTileStatus(next: MapTileStatus): void {
    const { total, done, failed } = this.tileStatus;
    if (next.total === total && next.done === done && next.failed === failed) return;
    this.tileStatus = next;
    this.onTileStatus?.(next);
  }

  private holdsTile(kind: TileKind, row: VisibleTileRow): boolean {
    const held = kind === "raster" ? this.session.hasTile(row.z, row.x, row.y) : this.session.hasVectorTile(row.z, row.x, row.y);
    return held || (kind === "raster" ? this.tileMiss : this.vectorTileMiss).has(row.key);
  }

  private missingRows(kind: TileKind, rows: VisibleTileRow[]): VisibleTileRow[] {
    const requested = (row: VisibleTileRow): number => Number(this.inflight.has(`${kind}:${row.key}`));
    return rows.filter((row) => !this.holdsTile(kind, row)).sort((a, b) => requested(b) - requested(a));
  }

  /** 🔁️ Restarts the visible tile requests at once, forgetting which tiles were reported missing. */
  retryTiles(): void {
    this.cancelRefresh();
    this.abortRequests();
    this.tileMiss.clear();
    this.vectorTileMiss.clear();
    void this.refreshTiles();
  }

  /** 🩹️ Retries only when visible tiles are still missing or in flight — called once the network or the page is back. */
  recoverTiles(): void {
    const { total, done, failed } = this.tileStatus;
    if (failed > 0 || done < total) this.retryTiles();
  }

  private cancelRefresh(): void {
    this.activeRefresh?.controller.abort();
    this.activeRefresh = null;
  }

  private abortRequests(wanted: ReadonlySet<string> = new Set()): void {
    for (const [id, request] of this.inflight) {
      if (wanted.has(id)) continue;
      this.inflight.delete(id);
      request.controller.abort();
    }
  }

  private pollVisibleTilesForRefresh(): void {
    if (!this.canvasEl || !this.session.rendererReady()) return;
    const raster = this.visibleRasterRevision();
    const vector = this.visibleVectorRevision();
    if (raster === this.lastPolledRevisions.raster && vector === this.lastPolledRevisions.vector) return;
    this.lastPolledRevisions = { raster, vector };
    this.scheduleRefreshTiles();
  }

  /** 🛫️ The one request in flight for a tile, shared by every refresh that wants it and kept until none does. */
  private requestTile(kind: TileKind, row: VisibleTileRow, retry: boolean): Promise<TileReply> {
    const id = `${kind}:${row.key}`;
    const pending = this.inflight.get(id);
    if (pending) return pending.reply;
    const controller = new AbortController();
    const reply = this.fetchTile(kind, row, retry, controller).finally(() => {
      if (this.inflight.get(id)?.controller === controller) this.inflight.delete(id);
    });
    this.inflight.set(id, { controller, reply });
    return reply;
  }

  private async fetchTile(kind: TileKind, row: VisibleTileRow, retry: boolean, request: AbortController): Promise<TileReply> {
    const urlTemplate = kind === "raster" ? this.tileUrlTemplate : this.vectorTileUrlTemplate;
    const url = urlTemplate.replace("{z}", String(row.z)).replace("{x}", String(row.x)).replace("{y}", String(row.y));
    const deadline = setTimeout(() => request.abort(), TILE_FETCH_TIMEOUT_MS);
    request.signal.addEventListener("abort", () => clearTimeout(deadline), { once: true });
    try {
      const res = await fetch(url, { signal: request.signal, cache: retry && !(kind === "raster" && this.directRaster) ? "reload" : "default" });
      if (request.signal.aborted) return { outcome: "retry" };
      if (!res.ok) {
        const status = res.status;
        if (status === 404 || status === 410) {
          (kind === "raster" ? this.tileMiss : this.vectorTileMiss).add(row.key);
          return { outcome: "settled" };
        }
        return { outcome: status === 408 || status === 425 || status === 429 || status >= 500 ? "retry" : "failed" };
      }
      const body = await readBoundedBody(res, MAX_TILE_BYTES);
      if (request.signal.aborted) return { outcome: "retry" };
      if (!body) return { outcome: "failed" };
      (kind === "raster" ? this.tileCache : this.vectorTileCache).set(row.key, body);
      return { body };
    } catch {
      return { outcome: "retry" };
    } finally {
      clearTimeout(deadline);
    }
  }

  /** 🧵️ Fetches a tile only when the Wasm session needs it. */
  private async uploadTileRow(kind: TileKind, row: VisibleTileRow, signal: AbortSignal, retry: boolean): Promise<TileOutcome> {
    if (signal.aborted) return "settled";
    const cache = kind === "raster" ? this.tileCache : this.vectorTileCache;
    if (this.holdsTile(kind, row)) return "settled";
    try {
      let buf = cache.get(row.key);
      if (!buf) {
        const reply = await untilAborted(this.requestTile(kind, row, retry), signal);
        if (!reply) return "settled";
        if ("outcome" in reply) return reply.outcome;
        buf = reply.body;
      }
      if (signal.aborted) return "settled";
      const bytes = new Uint8Array(buf);
      if (kind === "raster") this.session.uploadTile(row.z, row.x, row.y, bytes);
      else this.session.uploadVectorTile(row.z, row.x, row.y, bytes);
      this.invalidate();
      return "settled";
    } catch {
      if (signal.aborted) return "settled";
      cache.delete(row.key);
      return "retry";
    }
  }

  private async uploadTileRows(kind: TileKind, rows: VisibleTileRow[], signal: AbortSignal, retry = false, settle?: (outcome: TileOutcome) => void): Promise<VisibleTileRow[]> {
    let next = 0;
    const failed = new Array<boolean>(rows.length);
    const worker = async (): Promise<void> => {
      while (next < rows.length && !signal.aborted) {
        const index = next++;
        const outcome = await this.uploadTileRow(kind, rows[index], signal, retry);
        failed[index] = outcome === "retry";
        if (!failed[index]) settle?.(outcome);
      }
    };
    await Promise.all(Array.from({ length: Math.min(rows.length, MAX_CONCURRENT_TILE_FETCHES) }, worker));
    return rows.filter((_, index) => failed[index]);
  }

  private async refreshVisibleRows(kind: TileKind, rows: VisibleTileRow[], signal: AbortSignal, settle: (outcome: TileOutcome) => void): Promise<void> {
    let failed = await this.uploadTileRows(kind, rows, signal, false, settle);
    for (const delay of VISIBLE_TILE_RETRY_DELAYS_MS) {
      if (!failed.length || signal.aborted) return;
      await waitForTileRetry(delay, signal);
      failed = await this.uploadTileRows(kind, failed, signal, true, settle);
    }
    for (let index = 0; index < failed.length; index++) settle("failed");
  }

  /** 🔭️ Looks ahead around the view, except for a direct raster upstream: third-party tile policies allow the viewed tiles only. */
  private async prefetchTiles(revisions: TileRevisions, signal: AbortSignal): Promise<void> {
    if (signal.aborted) return;
    await Promise.all(this.prefetchRows(revisions).map(([kind, rows]) => this.uploadTileRows(kind, rows, signal)));
  }

  private prefetchRows(revisions: TileRevisions): [TileKind, VisibleTileRow[]][] {
    const rows: [TileKind, VisibleTileRow[]][] = [];
    if (revisions.raster !== null && !this.directRaster) rows.push(["raster", parseVisibleTilesJson(this.session.prefetchTilesJson())]);
    if (revisions.vector !== null) rows.push(["vector", parseVisibleTilesJson(this.session.prefetchVectorTilesJson())]);
    return rows;
  }

  private syncMapThemeFromDocument(): void {
    if (typeof document === "undefined") return;
    try {
      const json = serializeMapCanvasThemeJson(this.canvasEl);
      if (json !== this.lastMapThemeJson) {
        this.lastMapThemeJson = json;
        this.session.setMapThemeJson(json);
      }
    } catch {
      this.lastMapThemeJson = "";
    }
  }

  /** 🕰️ Starts painting in response to map changes. The map session applies camera changes synchronously. */
  startLoop(onFailure?: () => void): void {
    if (this.scheduler) return;
    this.scheduler = createDemandFrameScheduler(() => {
      if (this.disposed) return;
      try {
        this.pollVisibleTilesForRefresh();
        this.session.renderFrame();
        this.onFrame?.();
      } catch (error) {
        if (!onFailure) throw error;
        onFailure();
      }
    });
    this.scheduler.invalidate();
  }

  stopLoop(): void {
    this.scheduler?.dispose();
    this.scheduler = null;
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.cancelRefresh();
    this.abortRequests();
    this.tileRefreshDebounce.dispose();
    this.stopLoop();
    this.session.free();
    this.canvasEl = null;
  }
}
//#endregion MapRenderer
//#endregion 🔖️TiledMapHost
