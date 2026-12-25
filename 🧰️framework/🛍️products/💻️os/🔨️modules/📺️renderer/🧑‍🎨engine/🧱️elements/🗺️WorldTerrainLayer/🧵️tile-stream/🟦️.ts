/** 🧵️ Owns a `TerrainSession`, fetches, uploads and evicts DEM tiles as the camera moves, and publishes the tile geometries and the {@link ../🚦️load-status/🟦️.ts load status}. */
import { publishedPageUrl } from "@semio-tech/framework/assets/published-page";
import type { TerrainWasmSession } from "../../🪪️WasmSessionLoader/🟦️.tsx";
import { parseTerrainPick, type TerrainElevationPick, type TerrainLoadFailure, type TerrainLoadStatus } from "../🚦️load-status/🟦️.ts";

const TERRAIN_TILE_REFRESH_DEBOUNCE_MS = 150;
const MAX_CONCURRENT_TERRAIN_TILE_FETCHES = 8;
const TERRAIN_TILE_TIMEOUT_MS = 12000;
const TERRAIN_TILE_RETRY_MS = 1000;
const TERRAIN_TILE_MAX_RETRY_MS = 30000;

export type TerrainTileSource = {
  readonly tileUrlTemplate: string;
  readonly elevationGridJson?: string;
  readonly projectOriginLon: number;
  readonly projectOriginLat: number;
  readonly exaggeration: number;
  readonly sun?: { readonly azimuthDegrees: number; readonly altitudeDegrees: number };
};

export type TerrainTilePorts<Geometry, Mesh> = {
  readonly createSession: () => Promise<TerrainWasmSession>;
  readonly geometry: (mesh: Mesh) => Geometry;
  readonly publish: (status: TerrainLoadStatus) => void;
  readonly shade?: (geometry: Geometry, exaggeration: number, sun: NonNullable<TerrainTileSource["sun"]>) => boolean;
};

type TerrainTileRow = { readonly z: number; readonly x: number; readonly y: number; readonly key: string };
type TerrainTileRetry = { readonly delay: number; readonly readyAt: number };

export class TerrainTileRenderer<Geometry extends { dispose(): void }, Mesh = unknown> {
  private disposed = false;
  private starting = false;
  private stopped = false;
  private pickFailed = false;
  private strokeLimited = false;
  private session: TerrainWasmSession | null = null;
  private cameraJson: string | null = null;
  private sun: TerrainTileSource["sun"];
  private visible = new Map<string, TerrainTileRow>();
  private readonly requests = new Map<string, AbortController>();
  private readonly retries = new Map<string, TerrainTileRetry>();
  private refreshTimer: ReturnType<typeof setTimeout> | null = null;
  private retryTimer: ReturnType<typeof setTimeout> | null = null;
  private readonly geometries = new Map<string, Geometry>();
  private source: TerrainTileSource;
  private readonly onGeometriesChanged: (geometries: Map<string, Geometry>) => void;
  private readonly ports: TerrainTilePorts<Geometry, Mesh>;

  constructor(source: TerrainTileSource, onGeometriesChanged: (geometries: Map<string, Geometry>) => void, ports: TerrainTilePorts<Geometry, Mesh>) {
    this.source = source;
    this.sun = source.sun;
    this.onGeometriesChanged = onGeometriesChanged;
    this.ports = ports;
  }

  async init(): Promise<void> {
    if (this.disposed || this.starting || this.session) return;
    if (!this.source.elevationGridJson && !this.source.tileUrlTemplate.trim()) return this.fail("source");
    this.starting = true;
    this.ports.publish({ kind: "engine" });
    let session: TerrainWasmSession | null = null;
    try {
      session = await this.ports.createSession();
      if (this.disposed) return session.free();
      const { elevationGridJson, projectOriginLon, projectOriginLat, exaggeration } = this.source;
      session.set_project_origin(projectOriginLon, projectOriginLat);
      session.set_exaggeration(exaggeration);
      if (this.sun) session.set_sun(this.sun.azimuthDegrees, this.sun.altitudeDegrees);
      if (elevationGridJson && !session.set_elevation_grid_json(elevationGridJson)) {
        session.free();
        return this.fail("grid");
      }
      this.session = session;
      this.refresh();
    } catch {
      session?.free();
      if (!this.disposed) this.fail("engine");
    } finally {
      this.starting = false;
    }
  }

  retry(): void {
    if (this.disposed) return;
    this.stopped = false;
    this.pickFailed = false;
    this.retries.clear();
    if (!this.session) void this.init();
    else this.pump();
  }

  /** 🔄️ Takes an edited grid, origin or exaggeration into the running session; each mounted tile stays until its new mesh replaces it. */
  update(source: TerrainTileSource): void {
    const previous = this.source;
    const { elevationGridJson, projectOriginLon, projectOriginLat, exaggeration } = source;
    if (this.disposed || (elevationGridJson === previous.elevationGridJson && projectOriginLon === previous.projectOriginLon && projectOriginLat === previous.projectOriginLat && exaggeration === previous.exaggeration)) return;
    this.source = source;
    const session = this.session;
    if (!session) return void this.init();
    try {
      session.set_project_origin(projectOriginLon, projectOriginLat);
      session.set_exaggeration(exaggeration);
      if (elevationGridJson && elevationGridJson !== previous.elevationGridJson && !session.set_elevation_grid_json(elevationGridJson)) return this.fail("grid");
    } catch {
      return this.fail("engine");
    }
    this.retries.clear();
    this.pickFailed = false;
    for (const row of this.visible.values()) this.remesh(session, row);
    this.refresh();
  }

  /** ☀️ Re-lights the loaded tiles, in place where the `shade` port can; nothing is fetched again. */
  relight(sun: NonNullable<TerrainTileSource["sun"]>): void {
    if (this.disposed || (this.sun?.azimuthDegrees === sun.azimuthDegrees && this.sun.altitudeDegrees === sun.altitudeDegrees)) return;
    this.sun = sun;
    const session = this.session;
    if (!session) return;
    session.set_sun(sun.azimuthDegrees, sun.altitudeDegrees);
    let shaded = false;
    for (const row of this.visible.values()) {
      const geometry = this.geometries.get(row.key);
      if (geometry && this.ports.shade?.(geometry, this.source.exaggeration, sun)) shaded = true;
      else this.remesh(session, row);
    }
    if (shaded) this.onGeometriesChanged(new Map(this.geometries));
  }

  /** 🚧️ Shows or clears the notice that the brush stroke was cut at the sample limit. */
  limitStroke(limited: boolean): void {
    if (this.strokeLimited === limited) return;
    this.strokeLimited = limited;
    this.report();
  }

  cancel(): void {
    this.stopped = true;
    if (this.retryTimer !== null) clearTimeout(this.retryTimer);
    this.retryTimer = null;
    for (const request of this.requests.values()) request.abort();
    this.report();
  }

  scheduleRefresh(cameraJson: string): void {
    if (this.disposed || this.cameraJson === cameraJson) return;
    this.cameraJson = cameraJson;
    if (this.refreshTimer !== null) clearTimeout(this.refreshTimer);
    this.refreshTimer = setTimeout(() => {
      this.refreshTimer = null;
      this.refresh();
    }, TERRAIN_TILE_REFRESH_DEBOUNCE_MS);
  }

  getTerrainOverlayTile<Tile>(key: string, overlaysJson: string): Tile | null {
    const row = this.visible.get(key);
    if (!row || !this.session) return null;
    try {
      return JSON.parse(this.session.terrain_overlay_tile_json(row.z, row.x, row.y, overlaysJson)) as Tile | null;
    } catch {
      return null;
    }
  }

  getOriginElevation(key: string): number | undefined {
    const row = this.visible.get(key);
    return row ? this.session?.terrain_origin_elevation(row.z, row.x, row.y) : undefined;
  }

  pickElevationGrid(origin: readonly number[], direction: readonly number[]): TerrainElevationPick | null {
    if (!this.source.elevationGridJson || !this.session) return null;
    let pick: TerrainElevationPick | null | undefined;
    try {
      pick = parseTerrainPick(this.session.pickElevationGridJson(JSON.stringify({ origin, direction })));
    } catch {
      pick = undefined;
    }
    if (this.pickFailed !== (pick === undefined)) {
      this.pickFailed = pick === undefined;
      this.report();
    }
    return pick ?? null;
  }

  dispose(): void {
    this.disposed = true;
    this.release();
  }

  private release(): void {
    if (this.refreshTimer !== null) clearTimeout(this.refreshTimer);
    if (this.retryTimer !== null) clearTimeout(this.retryTimer);
    this.refreshTimer = null;
    this.retryTimer = null;
    for (const request of this.requests.values()) request.abort();
    this.requests.clear();
    this.retries.clear();
    this.visible.clear();
    for (const geometry of this.geometries.values()) geometry.dispose();
    this.geometries.clear();
    this.session?.free();
    this.session = null;
  }

  private fail(failure: TerrainLoadFailure): void {
    const hadGeometries = this.geometries.size > 0;
    this.release();
    if (hadGeometries) this.onGeometriesChanged(new Map());
    this.ports.publish({ kind: "failed", failure });
  }

  private report(): void {
    if (this.disposed || !this.session) return;
    let loaded = 0;
    let failed = 0;
    let retrying = 0;
    for (const key of this.visible.keys()) {
      if (this.geometries.has(key)) loaded++;
      else if (this.retries.get(key)?.readyAt === Infinity) failed++;
      else if (this.retries.has(key)) retrying++;
    }
    this.ports.publish({ kind: "tiles", total: this.visible.size, loaded, failed, retrying, stopped: this.stopped, pick: this.pickFailed, ...(this.strokeLimited ? { strokeLimited: true } : {}) });
  }

  private refresh(): void {
    const session = this.session;
    if (!session || this.cameraJson === null) return;
    let rows: TerrainTileRow[];
    try {
      rows = JSON.parse(session.visible_terrain_tiles_json(this.cameraJson)) as TerrainTileRow[];
      if (!Array.isArray(rows)) return this.fail("engine");
    } catch {
      return this.fail("engine");
    }
    const previouslyVisible = this.visible;
    this.visible = new Map(rows.map((row) => [row.key, row]));
    let removedGeometry = false;
    for (const [key, row] of previouslyVisible) {
      if (this.visible.has(key)) continue;
      this.requests.get(key)?.abort();
      this.retries.delete(key);
      const geometry = this.geometries.get(key);
      if (!geometry) continue;
      geometry.dispose();
      this.geometries.delete(key);
      session.evict_terrain_tile(row.z, row.x, row.y);
      removedGeometry = true;
    }
    if (removedGeometry) this.onGeometriesChanged(new Map(this.geometries));
    this.pump();
  }

  private pump(): void {
    const session = this.session;
    if (!session) return;
    if (this.retryTimer !== null) clearTimeout(this.retryTimer);
    this.retryTimer = null;
    const now = performance.now();
    let nextRetry = Infinity;
    for (const row of this.stopped ? [] : this.visible.values()) {
      if (this.requests.size >= MAX_CONCURRENT_TERRAIN_TILE_FETCHES) break;
      if (this.geometries.has(row.key) || this.requests.has(row.key)) continue;
      const readyAt = this.retries.get(row.key)?.readyAt ?? now;
      if (readyAt > now) {
        nextRetry = Math.min(nextRetry, readyAt);
        continue;
      }
      if (this.source.elevationGridJson) {
        if (!this.publishMesh(session, row)) this.deferTile(row.key, false);
        continue;
      }
      const request = new AbortController();
      this.requests.set(row.key, request);
      void this.uploadOne(session, row, request).finally(() => {
        if (this.requests.get(row.key) === request) this.requests.delete(row.key);
        this.pump();
      });
    }
    if (Number.isFinite(nextRetry)) this.retryTimer = setTimeout(() => this.pump(), Math.max(1, nextRetry - performance.now()));
    this.report();
  }

  private deferTile(key: string, retry: boolean): void {
    const delay = Math.min(TERRAIN_TILE_MAX_RETRY_MS, (this.retries.get(key)?.delay ?? TERRAIN_TILE_RETRY_MS / 2) * 2);
    this.retries.set(key, { delay, readyAt: retry ? performance.now() + delay : Infinity });
  }

  private remesh(session: TerrainWasmSession, row: TerrainTileRow): void {
    const previous = this.geometries.get(row.key);
    if (!previous) return;
    if (!this.publishMesh(session, row)) {
      this.geometries.delete(row.key);
      this.onGeometriesChanged(new Map(this.geometries));
    }
    previous.dispose();
  }

  private publishMesh(session: TerrainWasmSession, { z, x, y, key }: TerrainTileRow): boolean {
    try {
      const mesh = JSON.parse(session.terrain_tile_mesh_json(z, x, y)) as Mesh | null;
      if (!mesh) return false;
      this.geometries.set(key, this.ports.geometry(mesh));
    } catch {
      return false;
    }
    this.retries.delete(key);
    this.onGeometriesChanged(new Map(this.geometries));
    return true;
  }

  private async uploadOne(session: TerrainWasmSession, row: TerrainTileRow, request: AbortController): Promise<void> {
    const { z, x, y, key } = row;
    const url = publishedPageUrl(this.source.tileUrlTemplate).replaceAll("{z}", String(z)).replaceAll("{x}", String(x)).replaceAll("{y}", String(y));
    const signal = AbortSignal.any([request.signal, AbortSignal.timeout(TERRAIN_TILE_TIMEOUT_MS)]);
    let bytes: Uint8Array;
    try {
      const response = await fetch(url, { signal });
      if (request.signal.aborted) return;
      if (!response.ok) return this.deferTile(key, response.status >= 500 || response.status === 408 || response.status === 429);
      bytes = new Uint8Array(await response.arrayBuffer());
    } catch {
      if (!request.signal.aborted) this.deferTile(key, true);
      return;
    }
    if (request.signal.aborted) return;
    try {
      if (!session.upload_elevation_tile(z, x, y, bytes)) return this.deferTile(key, false);
      if (this.publishMesh(session, row)) return;
      session.evict_terrain_tile(z, x, y);
    } catch {}
    this.deferTile(key, false);
  }
}
