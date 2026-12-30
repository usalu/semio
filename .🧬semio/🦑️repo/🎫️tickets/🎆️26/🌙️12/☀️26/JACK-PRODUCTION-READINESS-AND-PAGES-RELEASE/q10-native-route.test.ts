import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import fixture from "./q10-native-route.json";

test("q10 worker routes native and development cores through the retained HTTP owner", async () => {
  const { nativeShardCoreScopeV1, nativeSitePublicationV1 } = await import(resolve("🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🏷️publication/🟦️.ts"));
  const root = resolve(import.meta.dirname, "🗑️generated");
  const source = readFileSync(resolve(root, "q10-native-scope/blob/0ca01bb25021e556f76d05c9fb9f86b3d1578c939e634ffaa43e225182bda273"), "utf8");
  const start = source.indexOf("const coreModules = new ShardCoreModules(async (url, grant, signal) => {");
  const end = source.indexOf("\n});\nconst coreModuleHolder", start);
  expect(start).toBeGreaterThan(-1); expect(end).toBeGreaterThan(start);
  let body = source.slice(start, end + 4);
  body = body.replace('${nativeShardCoreScopeV1.toString()}', nativeShardCoreScopeV1.toString()).replace('${JSON.stringify(nativeSitePublicationV1)}', JSON.stringify(nativeSitePublicationV1)).replace('${JSON.stringify(BOOT_PROGRESS_CHANNEL)}', '"boot"').replace('${boundedCoreInputV1.toString()}', '(body => body)');
  const fetchSource = readFileSync(resolve(root, "pw/blob/203fb51fdcaaae4193de18d37966eae20179ecaeadad9007995b95cf4427eb8b"), "utf8");
  const fetchJs = new Bun.Transpiler({ loader: "ts" }).transformSync(fetchSource.replace("export async function", "async function"));
  const fetchOwner = new Function(fetchJs + ";return fetchPublishedCoreResponseV1;")();
  let requests = 0;
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch() { requests++; return new Response(new Uint8Array([0,97,115,109,1,0,0,0]), { headers: { "content-type": "application/wasm" } }); } });
  const base = `http://127.0.0.1:${server.port}`;
  const db = new Database(":memory:");
  try {
    for (const row of fixture) {
      let packed = 0;
      const owner = new Function("ShardCoreModules", "self", "URL", "packedCores", "fetchPublishedCoreResponse", "trackBootDownload", "traceCoreCompile", "WebAssembly", "Response", body + "\nreturn coreModules;");
      class Holder { load: Function; constructor(load: Function) { this.load = load; } }
      const self = { location: { href: base + row.worker }, __semioRoutes: () => row.development };
      const before = requests;
      const held = owner(Holder, self, URL, { load: async () => { packed++; return "packed"; } }, fetchOwner, (_url: string, value: unknown) => value, (_url: string, fn: Function) => fn(), { compileStreaming: async (response: Response) => (await response.arrayBuffer()).byteLength }, Response);
      const actual = await held.load((row.foreign ? `http://localhost:${server.port}` : base) + row.target, undefined, new AbortController().signal);
      const oracle = db.query("SELECT ?1 OR (?2 AND ?5 AND substr(?3,1,length(?4))=?4) AS direct").get(row.development ? 1 : 0, row.worker.includes("semio-site=") ? 1 : 0, row.target, "/site/", row.foreign ? 0 : 1) as { direct: number };
      expect(Boolean(oracle.direct)).toBe(row.direct);
      expect(packed === 0).toBe(row.direct);
      expect(requests - before).toBe(row.direct ? 1 : 0);
      expect(actual).toBe(row.direct ? 8 : "packed");
    }
  } finally { db.close(); server.stop(true); }
});
