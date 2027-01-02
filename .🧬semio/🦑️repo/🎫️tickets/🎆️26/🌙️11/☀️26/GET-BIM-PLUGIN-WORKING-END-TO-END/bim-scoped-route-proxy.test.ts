import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { checkScopedBimRouteResultV1, startScopedBimProxyV1 } from "./bim-scoped-route-proxy.ts";

const tree = "/🔌️plugin-modules.0123456789abcdef/";
const packageRoute = tree + "🏬️bim/";
const prefix = "/bim-route-check";
const entry = packageRoute + "🌉️bridge.js";

test("the browser scope proxies only the exact immutable plugin tree and preserves asset bytes", async () => {
  const requests: string[] = [];
  const original = '<html><head><title>BIM</title></head><body><script>window.start=[{"path":"' + entry + '"}];</script></body></html>';
  const upstream = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
    const path = decodeURI(new URL(request.url).pathname);
    requests.push(path);
    if (path === "/release.json") return Response.json({ trees: [tree] });
    if (path === "/") return new Response(original, { headers: { "content-type": "text/html" } });
    if (path === entry) return new Response("immutable bridge bytes", { headers: { "content-type": "application/javascript" } });
    return new Response("unrelated", { status: 404 });
  } });
  try {
    const scoped = await startScopedBimProxyV1(upstream.url, AbortSignal.timeout(10000));
    try {
      expect(scoped.packageRoute).toBe(packageRoute);
      const html = await fetch(scoped.origin).then(response => response.text());
      expect(html).toContain('name="semio-runtime-base" content="' + prefix + '/"');
      expect(html).toContain(JSON.stringify(prefix + entry));
      expect(await fetch(new URL(prefix + entry, scoped.origin), { headers: { "sec-fetch-dest": "script" } }).then(response => response.text())).toBe("immutable bridge bytes");
      expect((await fetch(new URL(entry, scoped.origin))).status).toBe(404);
      expect((await fetch(new URL(prefix + "/unrelated.js", scoped.origin))).status).toBe(404);
      expect(requests.filter(path => path === entry)).toHaveLength(1);
      expect(scoped.requests()).toEqual([{ path: prefix + entry, status: 200, destination: "script" }, { path: entry, status: 404, destination: "" }]);
    } finally { scoped.close(); }
  } finally { upstream.stop(true); }
});

test("scoped evidence requires a mounted editor with script traffic and no unprefixed requests", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ ok: number }, [number, number, number]>("select (?1 and ?2 and not ?3) as ok");
  for (const [mounted, script, leak] of [[1,1,0],[1,0,0],[0,1,0],[1,1,1]]) {
    const input = {
      packageRoute,
      mounted: Boolean(mounted),
      requests: [
        { path: prefix + packageRoute + "🔣️.json", status: 200, destination: "" },
        { path: prefix + entry, status: 200, destination: script ? "script" : "" },
        ...(leak ? [{ path: entry, status: 404, destination: "script" }] : []),
      ],
    };
    if (oracle.get(mounted!, script!, leak!)?.ok) expect(checkScopedBimRouteResultV1(input)).toEqual(input);
    else expect(() => checkScopedBimRouteResultV1(input)).toThrow();
  }
});
