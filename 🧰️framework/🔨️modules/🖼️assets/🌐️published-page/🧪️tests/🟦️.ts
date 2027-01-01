import { describe, expect, it } from "bun:test";
import { createDirectTileFetch, directRouteTile, directRouteUrl, installPublishedPageFetch, publishedModuleUrl, publishedPageUrl } from "../🟦️.ts";
import { isDirectTileTemplateV1, TILE_PROXY_TRANSPORT_LIMITS_V1 } from "../../🗺️tile-proxy/🟦️.ts";
import schema from "../../🗺️tile-proxy/🧬️schema/🔣️.json" with { type: "json" };
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };

type Session = (typeof corpus.sessions)[number];

function upstream(session: Pick<Session, "gone"> & { endpoint: readonly (string | number)[] }, requests: string[], inits: RequestInit[] = []) {
  let asked = 0;
  return async (url: string, init: RequestInit): Promise<Response> => {
    requests.push(url);
    inits.push(init);
    if (url !== corpus.routes["/vt"].upstream) return new Response("tile", { status: session.gone.some((prefix) => url.startsWith(prefix)) ? 404 : 200 });
    const answer = session.endpoint[Math.min(asked++, session.endpoint.length - 1)]!;
    if (answer === "offline") throw new TypeError("offline");
    if (typeof answer === "number") return new Response(null, { status: answer });
    if (answer === "not json") return new Response(answer);
    const template = answer === "oversized" ? "https://tiles.example/{z}/{x}/{y}.pbf" : answer;
    return Response.json({ tiles: [template], padding: answer === "oversized" ? "x".repeat(TILE_PROXY_TRANSPORT_LIMITS_V1.templateBytes) : "" });
  };
}

const tileOf = (path: string) => directRouteTile(path, corpus.routes, "/map/")!;

describe("direct tile routes", () => {
  it.each(corpus.paths)("reads $name", ({ base, path, tile, url, published }) => {
    const found = directRouteTile(path, corpus.routes, base);
    expect(found ? [found.z, found.x, found.y] : null).toEqual(tile);
    expect(directRouteUrl(path, corpus.routes, base) ?? null).toBe(url);
    expect(publishedPageUrl(path, {}, base, corpus.routes)).toBe(published);
  });

  it("admits exactly the templates and route maps Ajv admits", async () => {
    const { default: Ajv } = await import("ajv");
    const ajv = new Ajv({ strict: true }).addSchema(schema);
    const template = ajv.compile({ $ref: `${schema.$id}#/definitions/DirectTileTemplateV1` });
    for (const [values, admitted] of [[corpus.templates.admitted, true], [corpus.templates.refused, false]] as const) {
      for (const value of values) expect([template(value), isDirectTileTemplateV1(value)], value).toEqual([admitted, admitted]);
    }
    expect(ajv.compile({ $ref: `${schema.$id}#/definitions/DirectRoutesV1` })(corpus.routes)).toBe(true);
  });

  it.each(corpus.sessions)("$name", async (session) => {
    const requests: string[] = [], inits: RequestInit[] = [];
    let now = 0;
    const tiles = createDirectTileFetch(upstream(session, requests, inits), () => now);
    for (const step of session.steps) {
      now = step.at;
      requests.length = 0;
      const responses = await Promise.all(step.paths.map((path) => tiles(tileOf(path), { method: "GET" })));
      expect(responses.map((response) => response.status), `at ${step.at}`).toEqual(step.statuses);
      expect(requests, `at ${step.at}`).toEqual(step.requests);
    }
    for (const init of inits) expect(init.headers).toBeUndefined();
  });

  it("lets one tile give up while the shared resolution goes on", async () => {
    let answer!: (response: Response) => void;
    const requests: string[] = [];
    const tiles = createDirectTileFetch((url) => {
      requests.push(url);
      return url === corpus.routes["/vt"].upstream ? new Promise<Response>((resolve) => (answer = resolve)) : Promise.resolve(new Response("tile"));
    });
    const abandoned = new AbortController();
    const first = tiles(tileOf("/vt/1/0/0.pbf"), { signal: abandoned.signal });
    const second = tiles(tileOf("/vt/1/0/1.pbf"), {});
    abandoned.abort(new Error("left the view"));
    await expect(first).rejects.toThrow("left the view");
    answer(Response.json({ tiles: ["https://tiles.example/a/{z}/{x}/{y}.pbf"] }));
    expect((await second).status).toBe(200);
    expect(requests).toEqual([corpus.routes["/vt"].upstream, "https://tiles.example/a/1/0/1.pbf"]);
  });

  it("sends page requests of a direct route to the upstream and drops custom headers", async () => {
    const scope = globalThis as unknown as { fetch: typeof fetch; location?: unknown; [key: symbol]: unknown };
    const installed = Symbol.for("semio.publishedPageFetch");
    const before = { fetch: scope.fetch, location: scope.location, installed: scope[installed], routes: process.env.SEMIO_DIRECT_ROUTES };
    const requests: string[] = [], inits: RequestInit[] = [];
    const answer = upstream({ endpoint: ["https://tiles.example/a/{z}/{x}/{y}.pbf"], gone: [] }, requests, inits);
    try {
      delete scope[installed];
      process.env.SEMIO_DIRECT_ROUTES = JSON.stringify(corpus.routes);
      scope.fetch = ((input: string, init: RequestInit) => answer(input, init)) as typeof fetch;
      scope.location = { origin: "https://site.example" };
      installPublishedPageFetch();
      await scope.fetch("/vt/3/4/5.pbf", { headers: { "X-Custom": "1" }, cache: "reload" });
      await scope.fetch(new Request("https://site.example/dem/3/4/5.png", { headers: { "X-Custom": "1" } }));
      expect(requests).toEqual([corpus.routes["/vt"].upstream, "https://tiles.example/a/3/4/5.pbf", "https://dem.example/3/4/5.png"]);
      expect(inits.map((init) => init.headers)).toEqual([undefined, undefined, undefined]);
      expect(inits[1]!.cache).toBe("reload");
    } finally {
      scope.fetch = before.fetch;
      scope.location = before.location;
      scope[installed] = before.installed;
      if (before.routes === undefined) delete process.env.SEMIO_DIRECT_ROUTES;
      else process.env.SEMIO_DIRECT_ROUTES = before.routes;
    }
  });
});

it("relocates only declared release assets and keeps mutating requests at their endpoint", async () => {
  const scope = globalThis as unknown as { fetch: typeof fetch; location?: unknown; document?: unknown; [key: symbol]: unknown };
  const key = Symbol.for("semio.publishedPageFetch");
  const before = { fetch: scope.fetch, location: scope.location, document: scope.document, installed: scope[key] };
  const origin = "https://site.example", base = new URL("/release/", origin);
  const path = corpus.paths[0]!.path, endpoint = new URL(path, origin);
  const requests: string[] = [];
  try {
    delete scope[key];
    scope.location = { origin };
    scope.document = { baseURI: base.href, querySelector: (selector: string) => selector.includes("semio-runtime-assets") ? { getAttribute: () => JSON.stringify(["/dem/", "/🔤️fonts/"]) } : null };
    scope.fetch = (async (input, init) => {
      const request = new Request(input instanceof Request ? input : new URL(String(input), origin), init);
      requests.push(`${request.method} ${request.url} ${await request.text()}`);
      return new Response(null);
    }) as typeof fetch;
    installPublishedPageFetch();
    await scope.fetch(path, { method: "post", body: "string" });
    await scope.fetch(endpoint, { method: "PUT", body: "url" });
    await scope.fetch(new Request(endpoint), { method: "PATCH", body: "request" });
    await scope.fetch(endpoint, { method: "head" });
    const catalog = new URL("/api/catalog", origin);
    await scope.fetch(new Request(catalog));
    await scope.fetch(new Request(endpoint));
    const font = "/🔤️fonts/role.woff2";
    await scope.fetch(font);
    await scope.fetch(new URL(font, origin));
    expect(requests).toEqual([
      `POST ${endpoint.href} string`, `PUT ${endpoint.href} url`, `PATCH ${endpoint.href} request`,
      `HEAD ${new URL(path.slice(1), base).href} `,
      `GET ${catalog.href} `, `GET ${new URL(path.slice(1), base).href} `,
      `GET ${new URL(font.slice(1), base).href} `, `GET ${new URL(font.slice(1), base).href} `,
    ]);
  } finally {
    scope.fetch = before.fetch;
    scope.location = before.location;
    scope.document = before.document;
    scope[key] = before.installed;
  }
});

it("shares the scoped base for native module specifiers and directly generated asset URLs", () => {
  const scope = globalThis as unknown as { document?: unknown; location?: unknown };
  const before = { document: scope.document, location: scope.location };
  const { base, origin, routes, paths } = corpus.immutableRelease;
  try {
    scope.location = { origin };
    scope.document = {
      baseURI: new URL("/map/", origin).href,
      querySelector: (selector: string) => {
        if (selector === 'meta[name="semio-runtime-base"]') return { getAttribute: () => base };
        if (selector === 'meta[name="semio-runtime-assets"]') return { getAttribute: () => JSON.stringify(routes) };
        return null;
      },
    };
    for (const { name, kind, input, expected } of paths) {
      const actual = kind === "module" ? publishedModuleUrl(input) : publishedPageUrl(input);
      expect(new URL(actual, origin).href, name).toBe(new URL(expected, origin).href);
      if (new URL(input, origin).origin !== origin) expect(actual, name).toBe(input);
    }
  } finally {
    scope.document = before.document;
    scope.location = before.location;
  }
});
