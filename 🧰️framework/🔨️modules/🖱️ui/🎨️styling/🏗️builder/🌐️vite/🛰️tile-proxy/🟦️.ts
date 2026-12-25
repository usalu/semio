import { ephemeralMap } from "../../../../../🫧️transient/🟦️.ts";
import { TILE_PROXY_TRANSPORT_LIMITS_V1, type TileProxyAssetSpecV1, parseTileProxyAssetSpecV1 } from "../../../../../🖼️assets/📦️packages/🟦️typescript/🗺️tile-proxy/🟦️.ts";
import { basename, dirname, join, resolve, relative, isAbsolute, sep } from "node:path";
import { link, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import type { AssetDeliveryModeV1 } from "../../../../../🖼️assets/📦️packages/🟦️typescript/🔍️resolver/🧭️dispatch/🟦️.ts";
import type { OwnedBuildMiddleware, OwnedBuildPlugin } from "../../../../🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { existsSync, lstatSync, mkdirSync, cpSync } from "node:fs";
import { serveFileWithValidatorsV1 } from "../📤️file-serving/🟦️.ts";

const DIRECT_ROUTES_DEFINE = "import.meta.env.SEMIO_DIRECT_ROUTES";
const TILE_STAGE_PREFIX = ".tile-";
const TILE_STAGE_NAME = /^\.tile-[\da-z]{6,}$/iu;

/** 🧩️ Extension implied by a resolved tile URL template's tail (`.png`, `.pbf`, …), `"bin"` if absent. */
function tileProxyExtFromTemplate(template: string): string {
  const clean = template.split(/[?#]/, 1)[0] ?? template;
  const ext = clean.split(".").pop();
  return ext && ext.length <= 4 ? ext : "bin";
}

function contentTypeForTileExt(ext: string): string {
  if (ext === "png") return "image/png";
  if (ext === "pbf" || ext === "mvt") return "application/x-protobuf";
  return "application/octet-stream";
}

const tileProxyTemplateCache = ephemeralMap<string, { readonly template: string; readonly at: number }>("framework.modules.ui.styling.packages.rust.vite.elements.assets.ts.tileProxyTemplateCache");
type TileProxyResult = { readonly ok: true; readonly ext: string } | { readonly ok: false; readonly status: number };
type TileProxyHold = { readonly status: number; readonly until: number };
type TileProxyUpstream = { active: number; readonly queue: (() => void)[]; hold?: TileProxyHold };
type TileProxyDownload = { readonly controller: AbortController; readonly result: Promise<TileProxyResult>; consumers: number };
const tileProxyDownloads = ephemeralMap<string, TileProxyDownload>("framework.modules.ui.styling.vite.tileProxyDownloads");
const tileProxyFailures = ephemeralMap<string, TileProxyHold>("framework.modules.ui.styling.vite.tileProxyFailures");
const tileProxyUpstreams = ephemeralMap<string, TileProxyUpstream>("framework.modules.ui.styling.vite.tileProxyUpstreams");

function tileProxyUpstream(upstream: string): TileProxyUpstream {
  const current = tileProxyUpstreams.get(upstream);
  if (current) return current;
  const created: TileProxyUpstream = { active: 0, queue: [] };
  tileProxyUpstreams.set(upstream, created);
  return created;
}

/** 🚥️ Waits for one of the upstream's request slots in arrival order; an aborted waiter leaves the queue, a full queue refuses. */
function admitTileProxyRequest(state: TileProxyUpstream, signal: AbortSignal): Promise<boolean> {
  if (state.active < TILE_PROXY_TRANSPORT_LIMITS_V1.upstreamConcurrency) {
    state.active++;
    return Promise.resolve(true);
  }
  if (state.queue.length >= TILE_PROXY_TRANSPORT_LIMITS_V1.upstreamQueue) return Promise.resolve(false);
  return new Promise((done, fail) => {
    const enter = (): void => {
      signal.removeEventListener("abort", leave);
      done(true);
    };
    const leave = (): void => {
      state.queue.splice(state.queue.indexOf(enter), 1);
      fail(signal.reason);
    };
    state.queue.push(enter);
    signal.addEventListener("abort", leave, { once: true });
  });
}

function releaseTileProxyRequest(state: TileProxyUpstream): void {
  const next = state.queue.shift();
  if (next) next();
  else state.active--;
}

function rememberTileProxyFailure(key: string, status: number): TileProxyResult {
  const ttl = status === 404 || status === 410 ? TILE_PROXY_TRANSPORT_LIMITS_V1.missTtlMs : TILE_PROXY_TRANSPORT_LIMITS_V1.errorTtlMs;
  tileProxyFailures.delete(key);
  tileProxyFailures.set(key, { status, until: Date.now() + ttl });
  for (const oldest of tileProxyFailures.keys()) {
    if (tileProxyFailures.size <= TILE_PROXY_TRANSPORT_LIMITS_V1.negativeEntries) break;
    tileProxyFailures.delete(oldest);
  }
  return { ok: false, status };
}

function heldTileProxyFailure(key: string, upstream: string): number | undefined {
  const now = Date.now();
  for (const hold of [tileProxyUpstreams.get(upstream)?.hold, tileProxyFailures.get(key)]) {
    if (hold && now < hold.until) return hold.status;
  }
  return undefined;
}

/** ⏳️ Holds the whole upstream back after a rate limit, or after unavailability that names its end, for at most the bounded `Retry-After`. */
function holdTileProxyUpstream(upstream: string, response: Response): void {
  if (response.status !== 429 && response.status !== 503) return;
  const header = response.headers.get("retry-after")?.trim() ?? "";
  const named = /^\d+$/u.test(header) ? Number(header) * 1000 : /[a-z]/iu.test(header) ? Date.parse(header) - Date.now() : Number.NaN;
  if (!Number.isFinite(named) && response.status !== 429) return;
  const wait = Number.isFinite(named) ? Math.min(Math.max(0, named), TILE_PROXY_TRANSPORT_LIMITS_V1.retryAfterMs) : TILE_PROXY_TRANSPORT_LIMITS_V1.errorTtlMs;
  const state = tileProxyUpstream(upstream);
  state.hold = { status: response.status, until: Math.max(Date.now() + wait, state.hold?.until ?? 0) };
}

async function boundedTileProxyBytes(response: Response, maximum: number): Promise<Uint8Array> {
  if (Number(response.headers.get("content-length")) > maximum) { await response.body?.cancel(); throw Error("tile proxy body exceeds its byte budget"); }
  if (!response.body) return new Uint8Array();
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let length = 0;
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      length += value.byteLength;
      if (length > maximum) throw Error("tile proxy body exceeds its byte budget");
      chunks.push(value);
    }
  } finally { await reader.cancel(); }
  const output = new Uint8Array(length);
  let offset = 0;
  for (const chunk of chunks) { output.set(chunk, offset); offset += chunk.byteLength; }
  return output;
}

/** 🧭️ Resolves a `tile-proxy` spec's `upstream` to a concrete `{z}/{x}/{y}` URL template: used
 * directly when it already contains `{z}`, otherwise treated as a TileJSON endpoint and resolved
 * (cached, 7-day TTL) for the owner-authored request headers. */
async function resolveTileProxyUrlTemplate(upstream: string, userAgent: string, signal: AbortSignal): Promise<string> {
  if (upstream.includes("{z}")) {
    return upstream;
  }
  const now = Date.now();
  const cacheKey = JSON.stringify([upstream, userAgent]);
  const cached = tileProxyTemplateCache.get(cacheKey);
  if (cached && now - cached.at < TILE_PROXY_TRANSPORT_LIMITS_V1.templateTtlMs) {
    return cached.template;
  }
  const res = await fetch(upstream, { headers: { "User-Agent": userAgent }, signal });
  if (!res.ok) {
    holdTileProxyUpstream(upstream, res);
    await res.body?.cancel();
    throw new Error(`tile proxy upstream TileJSON failed: ${res.status}`);
  }
  const json = JSON.parse(new TextDecoder().decode(await boundedTileProxyBytes(res, TILE_PROXY_TRANSPORT_LIMITS_V1.templateBytes))) as { tiles?: string[] };
  const template = json.tiles?.[0];
  if (typeof template !== "string" || !template.includes("{z}")) {
    throw new Error("tile proxy TileJSON missing tiles URL template");
  }
  tileProxyTemplateCache.set(cacheKey, { template, at: now });
  return template;
}

async function fetchTileProxyTileToCache(cacheRoot: string, upstream: string, z: number, x: number, y: number, userAgent: string, signal: AbortSignal): Promise<TileProxyResult> {
  const template = await resolveTileProxyUrlTemplate(upstream, userAgent, signal);
  const ext = tileProxyExtFromTemplate(template);
  const filePath = resolve(cacheRoot, `${z}/${x}/${y}.${ext}`);
  const relToRoot = relative(cacheRoot, filePath);
  if (relToRoot.startsWith("..") || isAbsolute(relToRoot)) {
    return { ok: false, status: 404 };
  }
  if (existsSync(filePath)) return { ok: true, ext };
  const url = template.replace("{z}", String(z)).replace("{x}", String(x)).replace("{y}", String(y));
  const upstreamRes = await fetch(url, { headers: { "User-Agent": userAgent }, signal });
  if (!upstreamRes.ok) {
    holdTileProxyUpstream(upstream, upstreamRes);
    await upstreamRes.body?.cancel();
    const status = upstreamRes.status;
    return { ok: false, status: status >= 400 && status < 600 ? status : 502 };
  }
  const buf = await boundedTileProxyBytes(upstreamRes, TILE_PROXY_TRANSPORT_LIMITS_V1.tileBytes);
  if (buf.length === 0) {
    return { ok: false, status: 404 };
  }
  signal.throwIfAborted();
  const directory = dirname(filePath);
  await mkdir(directory, { recursive: true });
  const stage = await mkdtemp(join(directory, TILE_STAGE_PREFIX));
  const body = join(stage, "body");
  try {
    await writeFile(body, buf, { signal });
    signal.throwIfAborted();
    await link(body, filePath).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "EEXIST") throw error;
    });
  } finally {
    await rm(stage, { recursive: true, force: true });
  }
  return { ok: true, ext };
}

/** 🚚️ One queued upstream download: the deadline runs from admission, and every failure but a consumer cancellation is remembered. */
async function downloadTileProxyTile(key: string, upstream: string, controller: AbortController, fetchTile: (signal: AbortSignal) => Promise<TileProxyResult>): Promise<TileProxyResult> {
  const state = tileProxyUpstream(upstream);
  if (!(await admitTileProxyRequest(state, controller.signal))) return { ok: false, status: 503 };
  const deadline = setTimeout(() => controller.abort("deadline"), TILE_PROXY_TRANSPORT_LIMITS_V1.requestMs);
  try {
    controller.signal.throwIfAborted();
    const held = heldTileProxyFailure(key, upstream);
    if (held !== undefined) return { ok: false, status: held };
    const result = await fetchTile(controller.signal);
    return result.ok ? result : rememberTileProxyFailure(key, result.status);
  } catch (error) {
    if (!controller.signal.aborted || controller.signal.reason === "deadline") rememberTileProxyFailure(key, 502);
    throw error;
  } finally {
    clearTimeout(deadline);
    releaseTileProxyRequest(state);
  }
}

function acquireTileProxyDownload(key: string, upstream: string, fetchTile: (signal: AbortSignal) => Promise<TileProxyResult>): TileProxyDownload {
  const current = tileProxyDownloads.get(key);
  if (current && !current.controller.signal.aborted) {
    current.consumers++;
    return current;
  }
  const controller = new AbortController();
  const result = downloadTileProxyTile(key, upstream, controller, fetchTile).finally(() => {
    if (tileProxyDownloads.get(key) === download) tileProxyDownloads.delete(key);
  });
  const download = { controller, result, consumers: 1 };
  tileProxyDownloads.set(key, download);
  return download;
}

/** 🌐️ Connect middleware serving `{route}/{z}/{x}/{y}.{ext}` tiles from `cacheRoot`, fetching
 * (and caching) from the declared upstream on a miss. Coordinates outside the pyramid or beyond `maxZoom` never reach the upstream. */
export function createTileProxyMiddleware(route: string, cacheRoot: string, upstream: string, mode: AssetDeliveryModeV1, userAgent: string, maxZoom: number = TILE_PROXY_TRANSPORT_LIMITS_V1.zoomCeiling): OwnedBuildMiddleware {
  const prefix = route.endsWith("/") ? route : `${route}/`;
  const pattern = new RegExp(`^${prefix.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(\\d+)/(-?\\d+)/(-?\\d+)\\.(\\w+)(?:\\?.*)?$`);
  return async (req, res, next) => {
    const match = req.url?.match(pattern);
    if (!match) {
      next();
      return;
    }
    const [, zs, xs, ys, ext] = match as unknown as [string, string, string, string, string];
    const z = Number(zs);
    const x = Number(xs);
    const y = Number(ys);
    if (z > maxZoom || x < 0 || y < 0 || x >= 2 ** z || y >= 2 ** z) {
      res.statusCode = 404;
      res.setHeader("Cache-Control", "no-store");
      res.end();
      return;
    }
    const filePath = resolve(cacheRoot, `${z}/${x}/${y}.${ext}`);
    const relToRoot = relative(cacheRoot, filePath);
    if (relToRoot.startsWith("..") || isAbsolute(relToRoot)) {
      next();
      return;
    }
    if (existsSync(filePath)) {
      serveFileWithValidatorsV1(req, res, filePath, contentTypeForTileExt(ext));
      return;
    }
    if (mode === "bundle") {
      res.statusCode = 404;
      res.end();
      return;
    }
    const key = JSON.stringify([filePath, upstream, userAgent]);
    const held = heldTileProxyFailure(key, upstream);
    if (held !== undefined) {
      res.statusCode = held;
      res.setHeader("Cache-Control", "no-store");
      res.end();
      return;
    }
    const download = acquireTileProxyDownload(key, upstream, (signal) => fetchTileProxyTileToCache(cacheRoot, upstream, z, x, y, userAgent, signal));
    let retired = false;
    const retire = (): void => {
      if (retired) return;
      retired = true;
      if (--download.consumers === 0 && tileProxyDownloads.get(key) === download) {
        tileProxyDownloads.delete(key);
        download.controller.abort();
      }
    };
    req.once("aborted", retire);
    req.socket.once("close", retire);
    res.once("close", retire);
    try {
      const result = await download.result;
      if (retired || req.socket.destroyed || res.destroyed || res.writableEnded) return;
      if (!result.ok) {
        res.statusCode = result.status;
        res.setHeader("Cache-Control", "no-store");
        res.end();
        return;
      }
      serveFileWithValidatorsV1(req, res, filePath, contentTypeForTileExt(result.ext));
    } catch {
      if (!retired && !req.socket.destroyed && !res.destroyed && !res.writableEnded) {
        res.statusCode = 502;
        res.setHeader("Cache-Control", "no-store");
        res.end();
      }
    } finally {
      retire();
      req.removeListener("aborted", retire);
      req.socket.removeListener("close", retire);
      res.removeListener("close", retire);
    }
  };
}

/** 🀄️ Generic dev/preview/build Vite plugin pair for one `tile-proxy` asset spec — replaces the
 * owner-authored route and request coordinates into the neutral transport. */
export function tileProxyVitePlugin(repoRoot: string, spec: TileProxyAssetSpecV1, mode: AssetDeliveryModeV1 = "fetch"): OwnedBuildPlugin[] {
  const admitted = parseTileProxyAssetSpecV1(spec);
  const cacheRoot = resolve(repoRoot, admitted.cache);
  const serveTiles = createTileProxyMiddleware(admitted.route, cacheRoot, admitted.upstream, mode, admitted.userAgent, admitted.maxZoom);
  let outDir = resolve(process.cwd(), "dist");
  let writeOutput = true;
  const plugins: OwnedBuildPlugin[] = [
    {
      name: `tile-proxy-serve${spec.route}`,
      enforce: "pre",
      configureServer(server) {
        server.middlewares.use(serveTiles);
      },
      configurePreviewServer(server) {
        server.middlewares.use(serveTiles);
      },
    },
  ];
  if (mode === "bundle" && admitted.staticDelivery === "direct") {
    plugins.push({
      name: `tile-proxy-direct${spec.route}`,
      config(config) {
        const earlier = config.define?.[DIRECT_ROUTES_DEFINE];
        const routes = typeof earlier === "string" ? (JSON.parse(JSON.parse(earlier) as string) as Record<string, unknown>) : {};
        return { define: { [DIRECT_ROUTES_DEFINE]: JSON.stringify(JSON.stringify({ ...routes, [admitted.route]: { upstream: admitted.upstream, maxZoom: admitted.maxZoom ?? TILE_PROXY_TRANSPORT_LIMITS_V1.zoomCeiling } })) } };
      },
    });
  } else if (mode === "bundle") {
    plugins.push({
      name: `tile-proxy-build${spec.route}`,
      apply: "build",
      enforce: "pre",
      configResolved(config) {
        outDir = resolve(config.root, config.build.outDir);
        writeOutput = config.build.write !== false;
      },
      closeBundle() {
        if (!writeOutput) return;
        const dist = outDir;
        mkdirSync(dist, { recursive: true });
        if (existsSync(cacheRoot)) {
          cpSync(cacheRoot, resolve(dist, spec.route.replace(/^\//, "")), {
            recursive: true,
            filter: (source) => {
              if (!TILE_STAGE_NAME.test(basename(source))) return true;
              const parents = relative(cacheRoot, dirname(source)).split(sep);
              if (parents.length !== 2 || parents.some((part) => !/^\d+$/u.test(part))) return true;
              return lstatSync(source, { throwIfNoEntry: false })?.isDirectory() === false;
            },
          });
        }
      },
    });
  }
  return plugins;
}
