import assert from "node:assert/strict";
import { siteModuleRouteV1 } from "./bim-site-route.mjs";

const prefix = "/bim-route-check";
const entryLimit = 1024;
const documentLimit = 1024 * 1024;
type RequestRow = Readonly<{ path: string; status: number; destination: string }>;
type RouteResult = Readonly<{ packageRoute: string; mounted: true; requests: readonly RequestRow[] }>;

async function readSmall(response: Response) {
  assert.ok(response.status === 200 && response.body, "Scoped upstream response unavailable");
  const chunks: Uint8Array[] = [];
  let length = 0;
  for await (const chunk of response.body) {
    length += chunk.length;
    assert.ok(length <= documentLimit, "Scoped upstream document exceeds its bound");
    chunks.push(chunk);
  }
  return new TextDecoder("utf-8", { fatal: true }).decode(Buffer.concat(chunks));
}

function scopeHtml(html: string, tree: string) {
  assert.ok(html.includes("<head>") && !/name=["']semio-runtime-(?:base|assets)["']/u.test(html), "Expected root-domain build HTML");
  const meta = '<meta name="semio-runtime-base" content="' + prefix + '/">' +
    '<meta name="semio-runtime-assets" content=\'' + JSON.stringify([tree]) + '\'>';
  let result = html.replace("<head>", "<head>" + meta);
  for (const spelling of new Set([tree, encodeURI(tree)])) {
    result = result.replaceAll('"path":"' + spelling, '"path":"' + prefix + spelling);
  }
  return result;
}

/** 🌐 Serves the sealed candidate with only its immutable plugin tree mounted under the test prefix. */
export async function startScopedBimProxyV1(upstream: URL, signal: AbortSignal) {
  assert.ok(upstream.protocol === "http:" && upstream.hostname === "127.0.0.1" &&
    upstream.href === upstream.origin + "/", "Expected a loopback candidate origin");
  const request = (path: string) => fetch(new URL(path, upstream), {
    signal, redirect: "error", headers: { "accept-encoding": "identity" },
  });
  const packageRoute = siteModuleRouteV1(JSON.parse(await readSmall(await request("/release.json"))));
  const tree = packageRoute.slice(0, -"🏬️bim/".length);
  const html = scopeHtml(await readSmall(await request("/")), tree);
  const rows: RequestRow[] = [];
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    async fetch(incoming) {
      const url = new URL(incoming.url);
      const path = decodeURI(url.pathname);
      if (incoming.method !== "GET" && incoming.method !== "HEAD") return new Response(null, { status: 405 });
      if (path === "/" || path === "/index.html") {
        return new Response(incoming.method === "HEAD" ? null : html, {
          headers: { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" },
        });
      }
      const scoped = path.startsWith(prefix + tree);
      const leaked = path.startsWith(tree);
      if (path.startsWith(prefix + "/") && !scoped) return new Response(null, { status: 404 });
      const evidence = scoped || leaked;
      if (evidence && rows.length === entryLimit) return new Response(null, { status: 429 });
      const destination = incoming.headers.get("sec-fetch-dest") ?? "";
      if (leaked) {
        rows.push({ path, status: 404, destination });
        return new Response(null, { status: 404 });
      }
      const target = new URL(upstream.origin);
      target.pathname = scoped ? url.pathname.slice(prefix.length) : url.pathname;
      target.search = url.search;
      const headers = new Headers({ "accept-encoding": "identity" });
      for (const header of ["range", "if-range", "if-none-match", "if-modified-since"]) {
        const value = incoming.headers.get(header);
        if (value !== null) headers.set(header, value);
      }
      const response = await fetch(target, {
        method: incoming.method, redirect: "error", headers,
        signal: AbortSignal.any([signal, incoming.signal]),
      });
      if (evidence) {
        if (rows.length === entryLimit) {
          await response.body?.cancel();
          return new Response(null, { status: 429 });
        }
        rows.push({ path, status: response.status, destination });
      }
      const forwarded = new Headers(response.headers);
      if (forwarded.has("content-encoding")) forwarded.delete("content-length");
      for (const header of ["content-encoding", "transfer-encoding", "connection", "keep-alive"]) forwarded.delete(header);
      return new Response(response.body, { status: response.status, headers: forwarded });
    },
  });
  return { origin: server.url.origin, packageRoute, requests: () => rows.slice(), close: () => server.stop(true) };
}

/** 🧾 Requires a real scoped descriptor and JavaScript load alongside a mounted BIM export. */
export function checkScopedBimRouteResultV1(value: unknown): RouteResult {
  assert.ok(value && typeof value === "object");
  const result = value as RouteResult;
  assert.equal(result.mounted, true);
  assert.match(result.packageRoute, /^\/🔌️plugin-modules\.[0-9a-f]{16}\/🏬️bim\/$/u);
  const tree = result.packageRoute.slice(0, -"🏬️bim/".length);
  assert.ok(Array.isArray(result.requests) && result.requests.length > 0 && result.requests.length <= entryLimit);
  for (const row of result.requests) {
    assert.ok(typeof row.path === "string" && row.path.length <= 2048 && row.path.startsWith(prefix + tree) &&
      Number.isInteger(row.status) && [200, 206, 304].includes(row.status) &&
      typeof row.destination === "string" && row.destination.length <= 32, "Plugin request escaped its scoped tree or failed");
  }
  const route = prefix + result.packageRoute;
  assert.ok(result.requests.some(row => row.path === route + "🔣️.json" && row.status === 200), "No scoped descriptor fetch");
  assert.ok(result.requests.some(row => row.path.startsWith(route) && row.path.endsWith(".js") &&
    row.destination === "script" && row.status === 200), "No scoped BIM script load");
  return result;
}
