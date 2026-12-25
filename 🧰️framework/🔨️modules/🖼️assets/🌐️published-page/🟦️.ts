/** 🛰️ Published page delivery: root-relative asset paths are prefixed with the CDN page that publishes them, and same-origin asset fetches are
 * relocated the same way. The route map is injected by a production build as `SEMIO_PLAY_PAGE_ORIGINS`. A root-relative path no CDN page claims
 * is placed below the runtime base route, the directory the bundle is served from, so one build runs under any sub-path; at the domain root,
 * and under a dev server, every function is the identity. A tile route a build may not copy is injected as `SEMIO_DIRECT_ROUTES` and resolves to
 * its upstream, so the visitor's browser requests it. */
/// <reference types="vite/client" />

/** 📖️ CDN page origins keyed by root route. Empty unless a production build injects them. */
export function readPublishedPageOrigins(): Readonly<Record<string, string>> {
  let raw: string | undefined;
  try { raw = import.meta.env.SEMIO_PLAY_PAGE_ORIGINS as string | undefined; } catch { return {}; }
  if (!raw) return {};
  const parsed = JSON.parse(raw) as unknown;
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("SEMIO_PLAY_PAGE_ORIGINS must be a route map");
  return Object.freeze(parsed as Record<string, string>);
}

/** 🛰️ Upstream URL templates keyed by the tile route a static build does not copy. Empty unless a build injects them. */
export function readDirectRoutes(): Readonly<Record<string, string>> {
  let raw: string | undefined;
  try { raw = import.meta.env.SEMIO_DIRECT_ROUTES as string | undefined; } catch { return {}; }
  if (!raw) return {};
  const parsed = JSON.parse(raw) as unknown;
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("SEMIO_DIRECT_ROUTES must be a route map");
  return Object.freeze(parsed as Record<string, string>);
}

/** 🎯️ The upstream URL of a `{route}/{z}/{x}/{y}.{ext}` path, or of its template, below a direct route; `undefined` for every other path. */
export function directRouteUrl(path: string, routes: Readonly<Record<string, string>> = readDirectRoutes()): string | undefined {
  for (const [route, template] of Object.entries(routes)) {
    if (!path.startsWith(`${route}/`)) continue;
    const tile = /^\/(\{z\}|\d+)\/(\{x\}|\d+)\/(\{y\}|\d+)\.\w+(?:[?#].*)?$/u.exec(path.slice(route.length));
    if (tile) return template.replace("{z}", tile[1]!).replace("{x}", tile[2]!).replace("{y}", tile[3]!);
  }
  return undefined;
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

/** 🌐️ Resolve a root-relative asset path to its direct upstream, else to the CDN page that publishes it, else below the runtime base route. Absolute URLs stay put. */
export function publishedPageUrl(path: string, origins: Readonly<Record<string, string>> = readPublishedPageOrigins(), base: string = readRuntimeBasePath(), routes: Readonly<Record<string, string>> = readDirectRoutes()): string {
  if (!path.startsWith("/") || path.startsWith("//")) return path;
  const direct = directRouteUrl(path, routes);
  if (direct !== undefined) return direct;
  const encoded = path.split(/[?#]/, 1)[0]!;
  if (/%(?:2f|5c)/iu.test(encoded)) return path;
  let pathname: string;
  try { pathname = decodeURIComponent(encoded); } catch { return path; }
  const key = Object.keys(origins).sort((a, b) => b.length - a.length).find((prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`));
  const origin = key === undefined ? undefined : origins[key];
  return origin === undefined ? belowRuntimeBase(path, pathname, base) : `${origin.replace(/\/$/, "")}${path}`;
}

/** 📍️ Points a same-origin asset request at the CDN page that publishes that route. */
export function relocatePublishedRequestUrl(url: string, pageOrigin: string, origins: Readonly<Record<string, string>> = readPublishedPageOrigins(), base: string = readRuntimeBasePath(), routes: Readonly<Record<string, string>> = readDirectRoutes()): string {
  let path = url;
  if (/^[a-z][a-z0-9+.-]*:/i.test(url)) {
    let parsed: URL;
    try { parsed = new URL(url); } catch { return url; }
    if (parsed.origin !== pageOrigin) return url;
    path = `${parsed.pathname}${parsed.search}${parsed.hash}`;
  }
  const next = publishedPageUrl(path, origins, base, routes);
  return next === path ? url : next;
}

const publishedFetchInstalled = Symbol.for("semio.publishedPageFetch");

/** 📮️ Sends root-relative and same-origin asset fetches to the page that publishes them. */
export function installPublishedPageFetch(): void {
  const origins = readPublishedPageOrigins();
  const scope = globalThis as typeof globalThis & { fetch?: typeof fetch; location?: { origin: string } };
  if ((Object.keys(origins).length === 0 && Object.keys(readDirectRoutes()).length === 0 && readRuntimeBasePath() === "/") || typeof scope.fetch !== "function" || typeof scope.location?.origin !== "string") return;
  const holder = scope as typeof scope & { [publishedFetchInstalled]?: true };
  if (holder[publishedFetchInstalled]) return;
  holder[publishedFetchInstalled] = true;
  const native = scope.fetch.bind(scope);
  const pageOrigin = scope.location.origin;
  scope.fetch = ((input: RequestInfo | URL, init?: RequestInit) => {
    if (typeof Request !== "undefined" && input instanceof Request) {
      if (input.method !== "GET" && input.method !== "HEAD") return native(input, init);
      const next = relocatePublishedRequestUrl(input.url, pageOrigin, origins, readRuntimeBasePath());
      return next === input.url ? native(input, init) : native(new Request(next, input), init);
    }
    const raw = typeof input === "string" ? input : input instanceof URL ? input.href : "";
    const next = raw ? relocatePublishedRequestUrl(raw, pageOrigin, origins, readRuntimeBasePath()) : "";
    return native((next || input) as RequestInfo | URL, init);
  }) as typeof fetch;
}

installPublishedPageFetch();
