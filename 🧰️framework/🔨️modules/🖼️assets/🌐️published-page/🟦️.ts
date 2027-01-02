/** 🛰️ Published page delivery: root-relative asset paths are prefixed with the CDN page that publishes them, and same-origin asset fetches are
 * relocated the same way. The route map is injected by a production build as `SEMIO_PLAY_PAGE_ORIGINS`. A root-relative path no CDN page claims
 * is placed below the runtime base route, the directory the bundle is served from, so one build runs under any sub-path; at the domain root,
 * and under a dev server, every function is the identity. A tile route a build may not copy is injected as `SEMIO_DIRECT_ROUTES` and resolves to
 * its upstream, so the visitor's browser requests it; a TileJSON upstream is resolved to its tile template by the installed fetch. */
/// <reference types="vite/client" />
import { isDirectTileTemplateV1, TILE_PROXY_TRANSPORT_LIMITS_V1 } from "../🗺️tile-proxy/🟦️.ts";

/** 🛰️ A tile route a static build does not copy: its `{z}/{x}/{y}` template or TileJSON endpoint, and the deepest level it serves.
 * @see ../🗺️tile-proxy/🧬️schema/🔣️.json */
export type DirectRouteV1 = { readonly upstream: string; readonly maxZoom: number };
/** 🧩️ One tile, or the `{z}/{x}/{y}` template, asked for below a direct route. */
export type DirectTileV1 = DirectRouteV1 & { readonly z: string; readonly x: string; readonly y: string };
type DirectRoutes = Readonly<Record<string, DirectRouteV1>>;
type TileFetch = (url: string, init: RequestInit) => Promise<Response>;
type TileTemplate = { template?: string; pending?: Promise<string | undefined>; askedAt: number; heldUntil: number };

/** 📖️ CDN page origins keyed by root route. Empty unless a production build injects them. */
export function readPublishedPageOrigins(): Readonly<Record<string, string>> {
  let raw: string | undefined;
  try { raw = import.meta.env.SEMIO_PLAY_PAGE_ORIGINS as string | undefined; } catch { return {}; }
  if (!raw) return {};
  const parsed = JSON.parse(raw) as unknown;
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("SEMIO_PLAY_PAGE_ORIGINS must be a route map");
  return Object.freeze(parsed as Record<string, string>);
}

/** 🛰️ Direct upstreams keyed by the tile route a static build does not copy. Empty unless a build injects them. */
export function readDirectRoutes(): DirectRoutes {
  let raw: string | undefined;
  try { raw = import.meta.env.SEMIO_DIRECT_ROUTES as string | undefined; } catch { return {}; }
  if (!raw) return {};
  const parsed = JSON.parse(raw) as unknown;
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("SEMIO_DIRECT_ROUTES must be a route map");
  return Object.freeze(parsed as Record<string, DirectRouteV1>);
}

/** 🔎️ The tile a `{route}/{z}/{x}/{y}.{ext}` path, or its template, asks of a direct route, with or without the runtime base prefix. */
export function directRouteTile(path: string, routes: DirectRoutes = readDirectRoutes(), base: string = readRuntimeBasePath()): DirectTileV1 | undefined {
  const local = base !== "/" && path.startsWith(base) ? path.slice(base.length - 1) : path;
  for (const [route, row] of Object.entries(routes)) {
    if (!local.startsWith(`${route}/`)) continue;
    const tile = /^\/(\{z\}|\d+)\/(\{x\}|\d+)\/(\{y\}|\d+)\.\w+(?:[?#].*)?$/u.exec(local.slice(route.length));
    if (tile) return { ...row, z: tile[1]!, x: tile[2]!, y: tile[3]! };
  }
  return undefined;
}

const tileUrl = (template: string, { z, x, y }: DirectTileV1): string => template.replace("{z}", z).replace("{x}", x).replace("{y}", y);

/** 🎯️ The upstream URL of a path below a direct route whose template is known at build time, down to its deepest level; `undefined` for every
 * other path. */
export function directRouteUrl(path: string, routes: DirectRoutes = readDirectRoutes(), base: string = readRuntimeBasePath()): string | undefined {
  const tile = directRouteTile(path, routes, base);
  return tile && isDirectTileTemplateV1(tile.upstream) && !(Number(tile.z) > tile.maxZoom) ? tileUrl(tile.upstream, tile) : undefined;
}

async function readTileTemplate(fetcher: TileFetch, endpoint: string, cache: RequestCache): Promise<string> {
  const response = await fetcher(endpoint, { cache, credentials: "omit", signal: AbortSignal.timeout(TILE_PROXY_TRANSPORT_LIMITS_V1.requestMs) });
  if (!response.ok || !response.body) {
    await response.body?.cancel();
    throw new Error(`TileJSON failed: ${response.status}`);
  }
  const reader = response.body.getReader(), decoder = new TextDecoder();
  let text = "", length = 0;
  for (let chunk = await reader.read(); !chunk.done; chunk = await reader.read()) {
    length += chunk.value.byteLength;
    if (length > TILE_PROXY_TRANSPORT_LIMITS_V1.templateBytes) {
      await reader.cancel();
      throw new Error("TileJSON exceeds its byte budget");
    }
    text += decoder.decode(chunk.value, { stream: true });
  }
  const template = (JSON.parse(text + decoder.decode()) as { tiles?: unknown[] }).tiles?.[0];
  if (!isDirectTileTemplateV1(template)) throw new Error("TileJSON names no https {z}/{x}/{y} template");
  return template;
}

function untilAborted<T>(promise: Promise<T>, signal: AbortSignal | null | undefined): Promise<T> {
  if (!signal) return promise;
  return new Promise((resolve, reject) => {
    if (signal.aborted) return reject(signal.reason);
    const abort = (): void => reject(signal.reason);
    signal.addEventListener("abort", abort, { once: true });
    void promise.then(resolve, reject).finally(() => signal.removeEventListener("abort", abort));
  });
}

/** 🚚️ Requests direct tiles without custom headers. Levels below the deepest one answer 404 unrequested. A TileJSON endpoint is asked once and
 * its template shared; while it fails, tiles answer 503 for a bounded pause and it is asked again afterwards. A tile gone from a template that
 * may have expired asks the endpoint once more, at most once per miss lifetime. */
export function createDirectTileFetch(fetcher: TileFetch, now: () => number = Date.now): (tile: DirectTileV1, init: RequestInit) => Promise<Response> {
  const templates = new Map<string, TileTemplate>();
  const templateOf = (endpoint: string, expired?: string): Promise<string | undefined> => {
    let state = templates.get(endpoint);
    if (!state) templates.set(endpoint, (state = { askedAt: 0, heldUntil: 0 }));
    const held = state;
    if (held.template !== expired && held.template !== undefined) return Promise.resolve(held.template);
    if (held.pending) return held.pending;
    if (now() < held.heldUntil || (expired !== undefined && now() - held.askedAt < TILE_PROXY_TRANSPORT_LIMITS_V1.missTtlMs)) return Promise.resolve(held.template);
    held.askedAt = now();
    held.pending = readTileTemplate(fetcher, endpoint, expired === undefined ? "default" : "no-cache").then(
      (template) => (held.template = template),
      () => {
        held.heldUntil = now() + TILE_PROXY_TRANSPORT_LIMITS_V1.errorTtlMs;
        return held.template;
      },
    ).finally(() => (held.pending = undefined));
    return held.pending;
  };
  return async (tile, { method, signal, cache }) => {
    if (Number(tile.z) > tile.maxZoom) return new Response(null, { status: 404 });
    const init: RequestInit = { method, signal, cache, credentials: "omit" };
    if (isDirectTileTemplateV1(tile.upstream)) return fetcher(tileUrl(tile.upstream, tile), init);
    const template = await untilAborted(templateOf(tile.upstream), signal);
    if (template === undefined) return new Response(null, { status: 503 });
    const response = await fetcher(tileUrl(template, tile), init);
    if (response.status !== 404 && response.status !== 410) return response;
    const next = await untilAborted(templateOf(tile.upstream, template), signal);
    if (next === undefined || next === template) return response;
    await response.body?.cancel();
    return fetcher(tileUrl(next, tile), init);
  };
}

/** 🧭️ The runtime base route: the directory path the bundle is served from, always ending in `/`. A document derives it from its base URL;
 * a worker of a production build from its own module URL, which lies one directory below the bundle root. Development serves the root. */
export function runtimeBasePath(documentBaseUri?: string, moduleUrl?: string, production = false): string {
  let source: URL | undefined;
  try { source = documentBaseUri !== undefined ? new URL(".", documentBaseUri) : production && moduleUrl !== undefined ? new URL("../", moduleUrl) : undefined; } catch { return "/"; }
  if (source === undefined || (source.protocol !== "http:" && source.protocol !== "https:")) return "/";
  try { return decodeURI(source.pathname); } catch { return source.pathname; }
}

let lastBaseUri: string | undefined, lastBasePath = "/";

/** 🏷️ The `<meta>` name by which a page states its bundle's directory, for a page that does not lie in it (a route page of a static site). */
export const RUNTIME_BASE_META = "semio-runtime-base";

/** 🗂️ Build-owned fetch routes that use the page’s immutable runtime base. */
export const RUNTIME_ASSET_ROUTES_META = "semio-runtime-assets";

/** 📍️ The runtime base route of the running page or worker: what the page states, else what its URL implies. */
export function readRuntimeBasePath(): string {
  const page = (globalThis as { document?: { baseURI?: string; querySelector?: (selector: string) => { getAttribute(name: string): string | null } | null } }).document;
  const stated = page?.querySelector?.(`meta[name="${RUNTIME_BASE_META}"]`)?.getAttribute("content");
  if (stated) return runtimeBasePath(new URL(stated, page!.baseURI).href);
  const baseUri = page?.baseURI;
  if (baseUri !== undefined) {
    if (baseUri !== lastBaseUri) { lastBasePath = runtimeBasePath(baseUri); lastBaseUri = baseUri; }
    return lastBasePath;
  }
  let production = false;
  try { production = import.meta.env.PROD === true; } catch { production = false; }
  return runtimeBasePath(undefined, import.meta.url, production);
}

function belowRuntimeBase(path: string, pathname: string, base: string): string {
  const prefix = base.slice(0, -1);
  return base === "/" || pathname === prefix || pathname.startsWith(base) ? path : `${prefix}${path}`;
}

/** 🌐️ Resolve a root-relative asset path to its direct upstream, else to the CDN page that publishes it, else below the runtime base route. Absolute URLs,
 * and direct tiles only the installed fetch can resolve, stay put. */
export function publishedPageUrl(path: string, origins: Readonly<Record<string, string>> = readPublishedPageOrigins(), base: string = readRuntimeBasePath(), routes: DirectRoutes = readDirectRoutes()): string {
  if (!path.startsWith("/") || path.startsWith("//")) return path;
  if (directRouteTile(path, routes, base)) return directRouteUrl(path, routes, base) ?? path;
  const encoded = path.split(/[?#]/, 1)[0]!;
  if (/%(?:2f|5c)/iu.test(encoded)) return path;
  let pathname: string;
  try { pathname = decodeURIComponent(encoded); } catch { return path; }
  const key = Object.keys(origins).sort((a, b) => b.length - a.length).find((prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`));
  const origin = key === undefined ? undefined : origins[key];
  return origin === undefined ? belowRuntimeBase(path, pathname, base) : `${origin.replace(/\/$/, "")}${path}`;
}

function samePagePath(url: string, pageOrigin: string): string | undefined {
  if (!/^[a-z][a-z0-9+.-]*:/i.test(url)) return url;
  let parsed: URL;
  try { parsed = new URL(url); } catch { return undefined; }
  return parsed.origin === pageOrigin ? `${parsed.pathname}${parsed.search}${parsed.hash}` : undefined;
}

/** 📍️ Points a same-origin asset request at the CDN page that publishes that route. */
export function relocatePublishedRequestUrl(url: string, pageOrigin: string, origins: Readonly<Record<string, string>> = readPublishedPageOrigins(), base: string = readRuntimeBasePath(), routes: DirectRoutes = readDirectRoutes()): string {
  const path = samePagePath(url, pageOrigin);
  if (path === undefined) return url;
  const next = publishedPageUrl(path, origins, base, routes);
  return next === path ? url : next;
}

function readRuntimeAssetRoutes(): readonly string[] | undefined {
  const scope = globalThis as typeof globalThis & { document?: Document };
  const stated = scope.document?.querySelector?.(`meta[name="${RUNTIME_ASSET_ROUTES_META}"]`)?.getAttribute("content");
  let assetRoutes: readonly string[] | undefined;
  if (stated != null) {
    try {
      const value: unknown = JSON.parse(stated);
      assetRoutes = Array.isArray(value) ? value.filter((route): route is string => typeof route === "string" && route.startsWith("/") && !route.startsWith("//")) : [];
    } catch { assetRoutes = []; }
  }
  return assetRoutes;
}

function runtimeAssetBase(path: string | undefined, base: string, assetRoutes: readonly string[] | undefined): string {
  let pathname = assetRoutes && path ? path.split(/[?#]/u, 1)[0]! : "";
  if (pathname.includes("%")) try { pathname = decodeURI(pathname); } catch {}
  return assetRoutes === undefined || assetRoutes.some((route) => route.endsWith("/") ? pathname.startsWith(route) : pathname === route) ? base : "/";
}

/** 🧭 Resolves a native module or asset URL against the published runtime. */
export function publishedModuleUrl(url: string): string {
  const pageOrigin = (globalThis as { location?: { origin?: string } }).location?.origin ?? "";
  const path = samePagePath(url, pageOrigin);
  if (path === undefined) return url;
  return relocatePublishedRequestUrl(url, pageOrigin, readPublishedPageOrigins(), runtimeAssetBase(path, readRuntimeBasePath(), readRuntimeAssetRoutes()), readDirectRoutes());
}

const publishedFetchInstalled = Symbol.for("semio.publishedPageFetch");

/** 📮️ Sends root-relative and same-origin asset fetches to the page that publishes them, and direct tiles to their upstream. */
export function installPublishedPageFetch(): void {
  const origins = readPublishedPageOrigins();
  const scope = globalThis as typeof globalThis & { fetch?: typeof fetch; location?: { origin: string } };
  const routes = readDirectRoutes();
  if ((Object.keys(origins).length === 0 && Object.keys(routes).length === 0 && readRuntimeBasePath() === "/") || typeof scope.fetch !== "function" || typeof scope.location?.origin !== "string") return;
  const holder = scope as typeof scope & { [publishedFetchInstalled]?: true };
  if (holder[publishedFetchInstalled]) return;
  holder[publishedFetchInstalled] = true;
  const native = scope.fetch.bind(scope);
  const pageOrigin = scope.location.origin;
  const directTiles = createDirectTileFetch(native);
  const assetRoutes = readRuntimeAssetRoutes();
  scope.fetch = ((input: RequestInfo | URL, init?: RequestInit) => {
    const request = typeof Request !== "undefined" && input instanceof Request ? input : undefined;
    const method = (init?.method ?? request?.method ?? "GET").toUpperCase();
    if (method !== "GET" && method !== "HEAD") return native(input, init);
    const path = samePagePath(request?.url ?? String(input), pageOrigin);
    const base = readRuntimeBasePath();
    const tile = path === undefined ? undefined : directRouteTile(path, routes, base);
    if (tile) return directTiles(tile, { method, signal: init?.signal ?? request?.signal, cache: init?.cache ?? request?.cache });
    const assetBase = runtimeAssetBase(path, base, assetRoutes);
    if (request) {
      const next = relocatePublishedRequestUrl(request.url, pageOrigin, origins, assetBase, routes);
      return next === request.url ? native(request, init) : native(new Request(new URL(next, request.url), request), init);
    }
    const raw = typeof input === "string" ? input : input instanceof URL ? input.href : "";
    const next = raw ? relocatePublishedRequestUrl(raw, pageOrigin, origins, assetBase, routes) : "";
    return native((next || input) as RequestInfo | URL, init);
  }) as typeof fetch;
}

installPublishedPageFetch();
