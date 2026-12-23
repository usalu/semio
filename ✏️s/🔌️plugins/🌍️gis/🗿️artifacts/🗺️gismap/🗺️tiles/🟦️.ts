import planSchema from "./🧬️schema/🔣️.json" with { type: "json" };
import { ephemeralMap } from "@semio-tech/framework";
import { mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

//#region 🔖️MapTileCache
/** 🗺️ Compliant User-Agent for OSM / MapLibre demotiles in map play. */
export const GIS_MAP_TILE_USER_AGENT = "ComposeGisMapPlay/0.1 (+https://github.com/usalu/semio; dev playground)";

/** 🗺️ Default dev prefetch bounds (Switzerland) for GIS map play. */
export const GIS_MAP_DEFAULT_PREFETCH_BOUNDS = Object.freeze({ ...planSchema.properties.bounds.default });

export type GisMapPrefetchBounds = {
  readonly west: number;
  readonly south: number;
  readonly east: number;
  readonly north: number;
};

export const GIS_MAP_OSM_TILE_MAX_Z = 19;
/** 🗺️ OpenFreeMap / OpenMapTiles planet MVT (OSM); matches raster detail up to z14. */
export const GIS_MAP_VECTOR_TILE_MAX_Z = 14;
export const GIS_MAP_OPENFREEMAP_TILEJSON = "https://tiles.openfreemap.org/planet";

/** 🌐️ Owner-controlled raster and vector upstream coordinates. */
export type GisMapTileProvidersV1 = { readonly rasterTemplate: string; readonly vectorTileJson: string; readonly userAgent: string };
export const GIS_MAP_TILE_PROVIDERS: GisMapTileProvidersV1 = { rasterTemplate: "https://tile.openstreetmap.org/{z}/{x}/{y}.png", vectorTileJson: GIS_MAP_OPENFREEMAP_TILEJSON, userAgent: GIS_MAP_TILE_USER_AGENT };

/** 🗺️ Highest raster zoom prefetched from a provider that permits bulk downloads (covers the building band's raster tile z in `🌍️gis-policy/🦀️.rs` `GIS_MAP_LOD_TILE_Z`). */
export const GIS_MAP_PREFETCH_RASTER_Z_MAX = 13;

export function mapTileCacheRoots(repoRoot: string): { readonly osm: string; readonly vt: string } {
  return {
    osm: resolve(repoRoot, ".🧬semio/🗺️map", "osm-tiles"),
    vt: resolve(repoRoot, ".🧬semio/🗺️map", "openfreemap-vt"),
  };
}

/** 🧾️ Where prefetch records the tiles it could not obtain (`definitions.TileFailures`). */
export function mapTileFailureManifestPath(repoRoot: string): string {
  return resolve(repoRoot, ".🧬semio/🗺️map", "prefetch-failures.json");
}

/** 🚫️ Bilingual refusal for bulk downloads from the public OSM raster servers. */
export const GIS_MAP_OSM_PREFETCH_REFUSAL = Object.freeze({
  en: "Raster prefetch refused: the OpenStreetMap Tile Usage Policy (https://operations.osmfoundation.org/policies/tiles/) prohibits bulk downloading from tile.openstreetmap.org. Use a self-hosted or licensed raster provider; tiles viewed interactively are still cached on demand.",
  de: "Raster-Vorabruf verweigert: Die Nutzungsrichtlinie für OpenStreetMap-Kacheln (https://operations.osmfoundation.org/policies/tiles/) verbietet den Massendownload von tile.openstreetmap.org. Verwende einen selbst betriebenen oder lizenzierten Rasteranbieter; interaktiv betrachtete Kacheln werden weiterhin bei Bedarf zwischengespeichert.",
});

/** 🛑️ Whether a raster URL template points at the public OSM tile servers. */
export function isPublicOsmTileTemplate(template: string): boolean {
  const host = new URL(template.replace(/\{[^}]*\}/g, "0")).hostname.replace(/\.$/, "");
  return host === "tile.openstreetmap.org" || host.endsWith(".tile.openstreetmap.org");
}

export type GisMapTileKind = "osm" | "vt";

const PNG_SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];

function isCompletePng(bytes: Uint8Array): boolean {
  if (bytes.length < PNG_SIGNATURE.length || PNG_SIGNATURE.some((value, index) => bytes[index] !== value)) return false;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let offset = PNG_SIGNATURE.length, first = true; offset + 12 <= bytes.length; first = false) {
    const length = view.getUint32(offset);
    const type = String.fromCharCode(...bytes.subarray(offset + 4, offset + 8));
    offset += 12 + length;
    if (first && type !== "IHDR") return false;
    if (type === "IEND") return offset === bytes.length;
  }
  return false;
}

function isCompleteVectorTile(bytes: Uint8Array): boolean {
  let offset = 0;
  const varint = (): number => {
    for (let value = 0, shift = 0; shift < 35 && offset < bytes.length; shift += 7) {
      const byte = bytes[offset++]!;
      value += (byte & 127) * 2 ** shift;
      if (byte < 128) return value;
    }
    return Number.NaN;
  };
  while (offset < bytes.length) {
    const tag = varint();
    const field = Math.floor(tag / 8);
    const length = varint();
    if (tag % 8 !== 2 || (field !== 3 && field < 16) || !(offset + length <= bytes.length)) return false;
    offset += length;
  }
  return bytes.length > 0;
}

/** 🔬️ Whether `bytes` hold a whole, untruncated raster PNG or vector MVT tile. */
export function isCompleteMapTile(kind: GisMapTileKind, bytes: Uint8Array): boolean {
  return kind === "osm" ? isCompletePng(bytes) : isCompleteVectorTile(bytes);
}

/** 🧭️ Web Mercator tile index for a lon/lat at zoom `z`. */
export function lonLatToTileXY(lon: number, lat: number, z: number): { x: number; y: number } {
  if (!Number.isInteger(z) || z < 0 || z > planSchema.properties.zMax.maximum || !Number.isFinite(lon) || lon < -180 || lon > 180 || !Number.isFinite(lat) || Math.abs(lat) > planSchema.properties.bounds.properties.north.maximum) throw Error("invalid map tile coordinate");
  const n = 2 ** z;
  const x = Math.floor(((lon + 180) / 360) * n);
  const latRad = (lat * Math.PI) / 180;
  const y = Math.floor(((1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2) * n);
  return { x: Math.max(0, Math.min(n - 1, x)), y: Math.max(0, Math.min(n - 1, y)) };
}

/** 📐️ Inclusive OSM tile index range covering `bounds` at zoom `z`. */
export function tileRangeForBounds(bounds: GisMapPrefetchBounds, z: number): { x0: number; x1: number; y0: number; y1: number } {
  const sw = lonLatToTileXY(bounds.west, bounds.south, z);
  const ne = lonLatToTileXY(bounds.east, bounds.north, z);
  return {
    x0: Math.min(sw.x, ne.x),
    x1: Math.max(sw.x, ne.x),
    y0: Math.min(sw.y, ne.y),
    y1: Math.max(sw.y, ne.y),
  };
}

export type GisMapTileCoord = { readonly z: number; readonly x: number; readonly y: number };

/** 📋️ Lists every tile in `bounds` for zoom levels `zMin`…`zMax` (inclusive). */
export function listMapTilesForBounds(bounds: GisMapPrefetchBounds, zMin: number, zMax: number, maxTiles = planSchema.properties.maxTiles.default): GisMapTileCoord[] {
  if (!Number.isInteger(zMin) || !Number.isInteger(zMax) || zMin < 0 || zMax < zMin || zMax > planSchema.properties.zMax.maximum || !Number.isInteger(maxTiles) || maxTiles < 1 || maxTiles > planSchema.properties.maxTiles.maximum || bounds.west > bounds.east || bounds.south > bounds.north) throw Error("invalid map tile plan");
  const lo = zMin;
  const hi = zMax;
  const out: GisMapTileCoord[] = [];
  for (let z = lo; z <= hi; z++) {
    const { x0, x1, y0, y1 } = tileRangeForBounds(bounds, z);
    if (out.length + (x1 - x0 + 1) * (y1 - y0 + 1) > maxTiles) throw Error("map tile plan exceeds its job budget");
    for (let x = x0; x <= x1; x++) {
      for (let y = y0; y <= y1; y++) {
        out.push({ z, x, y });
      }
    }
  }
  return out;
}

export type PrefetchMapTilesResult = {
  readonly downloaded: number;
  readonly skipped: number;
  readonly failed: number;
  readonly refused: number;
  readonly cancelled: boolean;
};

export type PrefetchMapTilesOptions = {
  readonly repoRoot: string;
  readonly bounds?: GisMapPrefetchBounds;
  readonly raster?: boolean;
  readonly vector?: boolean;
  readonly zMinRaster?: number;
  readonly zMaxRaster?: number;
  readonly zMinVector?: number;
  readonly zMaxVector?: number;
  readonly concurrency?: number;
  readonly skipExisting?: boolean;
  readonly delayMs?: number;
  readonly retryDelayMs?: number;
  readonly log?: (line: string) => void;
  readonly signal?: AbortSignal;
  readonly providers?: GisMapTileProvidersV1;
  readonly progress?: (completed: number, total: number) => void;
};

const limits = planSchema.definitions.TilePlanLimits.default;

class TileRejected extends Error {}

function pause(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise<void>(resolveDelay => {
    const done = () => { clearTimeout(timer); signal?.removeEventListener("abort", done); resolveDelay(); };
    const timer = setTimeout(done, ms);
    signal?.addEventListener("abort", done, { once: true });
    if (signal?.aborted) done();
  });
}

async function boundedTileBytes(response: Response, maximum: number): Promise<Uint8Array> {
  if (Number(response.headers.get("content-length")) > maximum) { await response.body?.cancel(); throw new TileRejected("map tile body exceeds its byte budget"); }
  if (!response.body) return new Uint8Array();
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let length = 0;
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      length += value.byteLength;
      if (length > maximum) throw new TileRejected("map tile body exceeds its byte budget");
      chunks.push(value);
    }
  } finally { await reader.cancel(); }
  const output = new Uint8Array(length);
  let offset = 0;
  for (const chunk of chunks) { output.set(chunk, offset); offset += chunk.byteLength; }
  return output;
}

type TileRequest = { readonly userAgent: string; readonly retryDelayMs: number; readonly signal?: AbortSignal };

function retryAfterMs(response: Response): number | undefined {
  const header = response.headers.get("retry-after");
  if (!header) return undefined;
  const ms = /^\d+$/u.test(header) ? Number(header) * 1000 : Date.parse(header) - Date.now();
  return Number.isFinite(ms) ? Math.max(0, Math.min(ms, limits.delayMs)) : undefined;
}

async function requestBytes(url: string, maximum: number, request: TileRequest, accept: (bytes: Uint8Array) => boolean): Promise<Uint8Array> {
  for (let attempt = 1; ; attempt++) {
    let wait = request.retryDelayMs * 2 ** (attempt - 1);
    try {
      request.signal?.throwIfAborted();
      const response = await fetch(url, { headers: { "User-Agent": request.userAgent }, signal: AbortSignal.any([AbortSignal.timeout(limits.requestMs), ...(request.signal ? [request.signal] : [])]) });
      if (!response.ok) {
        await response.body?.cancel();
        const transient = response.status === 408 || response.status === 425 || response.status === 429 || response.status >= 500;
        wait = retryAfterMs(response) ?? wait;
        throw transient ? Error(`HTTP ${response.status}`) : new TileRejected(`HTTP ${response.status}`);
      }
      const bytes = await boundedTileBytes(response, maximum);
      if (!accept(bytes)) throw Error("incomplete or invalid tile body");
      return bytes;
    } catch (error) {
      if (error instanceof TileRejected || request.signal?.aborted || attempt >= limits.attempts) throw error;
      await pause(wait, request.signal);
    }
  }
}

async function writeTileFile(filePath: string, bytes: Uint8Array | string): Promise<void> {
  const directory = dirname(filePath);
  await mkdir(directory, { recursive: true });
  const stage = await mkdtemp(join(directory, ".tile-"));
  try {
    await writeFile(join(stage, "body"), bytes);
    await rename(join(stage, "body"), filePath);
  } finally {
    await rm(stage, { recursive: true, force: true });
  }
}

async function cachedTileIsComplete(filePath: string, kind: GisMapTileKind): Promise<boolean> {
  const bytes = await readFile(filePath).catch((error: NodeJS.ErrnoException) => {
    if (error.code !== "ENOENT") throw error;
    return undefined;
  });
  if (!bytes) return false;
  if (bytes.length <= limits.tileBytes && isCompleteMapTile(kind, bytes)) return true;
  await rm(filePath, { force: true });
  return false;
}

const vectorTileTemplates = ephemeralMap<string, { template: string; at: number }>("gis.gismap.tiles.vector-templates");

function tileUrl(template: string, z: number, x: number, y: number): string {
  return template.replace("{z}", String(z)).replace("{x}", String(x)).replace("{y}", String(y));
}

function parseTileTemplate(bytes: Uint8Array): string | undefined {
  try {
    const template = (JSON.parse(new TextDecoder().decode(bytes)) as { tiles?: string[] }).tiles?.[0];
    return typeof template === "string" && template.includes("{z}") ? template : undefined;
  } catch {
    return undefined;
  }
}

async function resolveOpenFreeMapTileTemplate(tileJson: string, request: TileRequest): Promise<string> {
  const now = Date.now();
  const key = JSON.stringify([tileJson, request.userAgent]);
  const cached = vectorTileTemplates.get(key);
  if (cached && now - cached.at < limits.templateTtlMs) return cached.template;
  const template = parseTileTemplate(await requestBytes(tileJson, limits.templateBytes, request, bytes => parseTileTemplate(bytes) !== undefined))!;
  vectorTileTemplates.set(key, { template, at: now });
  return template;
}

type TileJob = { readonly kind: GisMapTileKind; readonly z: number; readonly x: number; readonly y: number };
type TileFailure = TileJob & { readonly reason: string };

async function fetchTileToCache(filePath: string, job: TileJob, providers: GisMapTileProvidersV1, request: TileRequest): Promise<void> {
  const template = job.kind === "osm" ? providers.rasterTemplate : await resolveOpenFreeMapTileTemplate(providers.vectorTileJson, request);
  const bytes = await requestBytes(tileUrl(template, job.z, job.x, job.y), limits.tileBytes, request, body => isCompleteMapTile(job.kind, body));
  request.signal?.throwIfAborted();
  await writeTileFile(filePath, bytes);
}

async function recordTileFailures(manifest: string, attempted: ReadonlySet<string>, failures: readonly TileFailure[]): Promise<void> {
  const key = (row: TileJob) => `${row.kind}/${row.z}/${row.x}/${row.y}`;
  const previous = await readFile(manifest, "utf8").then(text => JSON.parse(text) as TileFailure[]).catch(() => []);
  const rows = [...previous.filter(row => !attempted.has(key(row))), ...failures];
  if (rows.length === 0) await rm(manifest, { force: true });
  else await writeTileFile(manifest, JSON.stringify(rows, null, 2) + "\n");
}

/** ⬇️ Prefetches missing or broken raster and vector tiles into `.🧬semio/🗺️map`; the public OSM raster servers are refused. */
export async function prefetchMapTiles(options: PrefetchMapTilesOptions): Promise<PrefetchMapTilesResult> {
  const {
    repoRoot,
    bounds = GIS_MAP_DEFAULT_PREFETCH_BOUNDS,
    raster = true,
    vector = true,
    zMinRaster = 0,
    zMaxRaster = GIS_MAP_PREFETCH_RASTER_Z_MAX,
    zMinVector = 0,
    zMaxVector = GIS_MAP_VECTOR_TILE_MAX_Z,
    concurrency = 4,
    skipExisting = true,
    delayMs = 120,
    retryDelayMs = limits.retryDelayMs,
    providers = GIS_MAP_TILE_PROVIDERS,
    log = (line) => console.log(line),
  } = options;
  if (!Number.isInteger(concurrency) || concurrency < 1 || concurrency > limits.concurrency || !Number.isInteger(delayMs) || delayMs < 0 || delayMs > limits.delayMs || !Number.isInteger(retryDelayMs) || retryDelayMs < 0 || retryDelayMs > limits.delayMs) throw Error("invalid map prefetch scheduling");
  if (options.signal?.aborted) return { downloaded: 0, skipped: 0, failed: 0, refused: 0, cancelled: true };
  const { osm, vt } = mapTileCacheRoots(repoRoot);
  const jobs: TileJob[] = [];
  if (raster) {
    for (const { z, x, y } of listMapTilesForBounds(bounds, zMinRaster, Math.min(zMaxRaster, GIS_MAP_OSM_TILE_MAX_Z))) {
      jobs.push({ kind: "osm", z, x, y });
    }
  }
  if (vector) {
    for (const { z, x, y } of listMapTilesForBounds(bounds, zMinVector, Math.min(zMaxVector, GIS_MAP_VECTOR_TILE_MAX_Z))) {
      jobs.push({ kind: "vt", z, x, y });
    }
  }
  if (jobs.length > planSchema.properties.maxTiles.maximum) throw Error("map prefetch exceeds its job budget");
  const zoomLabel = `(raster z${zMinRaster}-${zMaxRaster}, vector z${zMinVector}-${zMaxVector})`;
  const refuseRaster = raster && isPublicOsmTileTemplate(providers.rasterTemplate);
  if (refuseRaster) {
    log(GIS_MAP_OSM_PREFETCH_REFUSAL.en);
    log(GIS_MAP_OSM_PREFETCH_REFUSAL.de);
  }
  const pathOf = (job: TileJob) => resolve(job.kind === "osm" ? osm : vt, `${job.z}/${job.x}/${job.y}.${job.kind === "osm" ? "png" : "pbf"}`);
  let skipped = 0;
  let refused = 0;
  const attempted = new Set<string>();
  const pending: TileJob[] = [];
  for (const job of jobs) {
    if (options.signal?.aborted) return { downloaded: 0, skipped, failed: 0, refused, cancelled: true };
    if (skipExisting && await cachedTileIsComplete(pathOf(job), job.kind)) {
      skipped++;
      attempted.add(`${job.kind}/${job.z}/${job.x}/${job.y}`);
    } else if (refuseRaster && job.kind === "osm") refused++;
    else pending.push(job);
  }
  log(`[gis/2d/play] prefetch ${jobs.length} tiles ${zoomLabel} (${skipped} cached, ${refused} refused, ${pending.length} to fetch)`);
  options.progress?.(skipped + refused, jobs.length);
  let downloaded = 0;
  const failures: TileFailure[] = [];
  const request: TileRequest = { userAgent: providers.userAgent, retryDelayMs, signal: options.signal };
  for (let i = 0; i < pending.length; i += concurrency) {
    if (options.signal?.aborted) break;
    await Promise.all(
      pending.slice(i, i + concurrency).map(async (job) => {
        try {
          await fetchTileToCache(pathOf(job), job, providers, request);
          downloaded++;
        } catch (error) {
          if (options.signal?.aborted) return;
          failures.push({ ...job, reason: error instanceof Error && error.message ? error.message : String(error) });
        }
        attempted.add(`${job.kind}/${job.z}/${job.x}/${job.y}`);
        options.progress?.(downloaded + failures.length + skipped + refused, jobs.length);
      }),
    );
    if (delayMs > 0 && i + concurrency < pending.length) {
      await pause(delayMs, options.signal);
    }
  }
  await recordTileFailures(mapTileFailureManifestPath(repoRoot), attempted, failures);
  const failed = failures.length;
  log(`[gis/2d/play] prefetch done: downloaded=${downloaded} skipped=${skipped} failed=${failed} refused=${refused}`);
  return { downloaded, skipped, failed, refused, cancelled: options.signal?.aborted === true };
}
//#endregion 🔖️MapTileCache
