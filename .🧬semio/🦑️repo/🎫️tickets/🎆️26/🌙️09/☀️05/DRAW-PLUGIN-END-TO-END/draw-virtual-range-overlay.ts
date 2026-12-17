/** 🧪 Serves the exact unpublished Draw browser overlay without copying source or changing component bytes. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
import { unzipSync } from "fflate";

const [rawPort, mode] = Bun.argv.slice(2);
const port = Number(rawPort);
assert(Number.isSafeInteger(port) && port > 0 && port <= 65535);
assert(mode === undefined || mode === "--check");
const workspace = process.cwd();
const ticket = resolve(workspace, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END");
const generated = resolve(ticket, "🗑️generated");
const digest = (bytes: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const decoder = new TextDecoder("utf-8", { fatal: true });
const archive = async (name: string, expected: string) => {
  const bytes = new Uint8Array(await Bun.file(resolve(generated, name)).arrayBuffer());
  assert.equal(digest(bytes), expected, `archive changed: ${name}`);
  return unzipSync(bytes);
};
const [full, native, race, pair] = await Promise.all([
  archive("draw-composed-verification-stage-dec12.zip", "fd1dfacf1d1886c408e5f06cd7b9d7be748e5354c2db11e3f3b74f816667df56"),
  archive("draw-range-cancel-cleanup-dec12.zip", "4919c976628ede925d694484cf2c0d769d9da2568d388fd90cce2d3d7e39faa5"),
  archive("draw-cancel-success-race.zip", "615cdf043c25223731c5bb3c3b0fb03c64fdbaddd61a6ae92f62ce0d14edcc5b"),
  archive("draw-interpreter-peer-dec12.zip", "02f6a802fc4be0c5cffc26f7ccc96536fa124892090a31d59ec2abce27ebe36a"),
]);
const entry = (zip: Record<string, Uint8Array>, name: string) => {
  const value = zip[name]; assert(value !== undefined, `archive entry missing: ${name}`); return value;
};
const json = (zip: Record<string, Uint8Array>, name: string) => JSON.parse(decoder.decode(entry(zip, name)));
const stage = json(full, "stage.json") as { version: number; bases: Record<string, string | null>; deletes: string[] };
const verification = json(full, "verification.json") as { livePublication: boolean; nativeControlsEnabled: boolean; sha256: Record<string, string> };
const paired = json(pair, "manifest.json") as Record<string, { index: number; peer: string; local: string | null; stage: string }>;
assert.equal(stage.version, 1); assert.equal(stage.deletes.length, 0); assert.equal(verification.livePublication, false); assert.equal(verification.nativeControlsEnabled, false);
const source = new Map<string, { before: string | null; after: string }>();
let integrityCount = 0, pairedCount = 0;
for (const [path, before] of Object.entries(stage.bases)) {
  assert(!isAbsolute(path) && !path.split("/").includes(".."));
  const file = resolve(workspace, path); assert(file.startsWith(workspace + sep));
  const staged = entry(full, "tree/" + path), expected = verification.sha256[path];
  assert.equal(digest(staged), expected, `staged bytes changed: ${path}`); integrityCount++;
  if (!/\.(?:ts|tsx|json)$/u.test(path)) continue;
  let live: Uint8Array | null;
  try { live = await readFile(file); } catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error; live = null; }
  const liveHash = live === null ? null : digest(live);
  if (liveHash !== before) {
    const row = paired[path]; assert(row && row.peer === before && row.local === liveHash && row.stage === expected, `unguarded source divergence: ${path}`);
    assert.equal(digest(entry(pair, "peer/" + row.index)), row.peer);
    if (row.local !== null) assert.equal(digest(entry(pair, "local/" + row.index)), row.local);
    pairedCount++;
  }
  source.set(file, { before: liveHash, after: decoder.decode(staged) });
}
assert.equal(integrityCount, Object.keys(verification.sha256).length);
const nativeManifest = json(native, "manifest.json") as Record<string, { base: string; sha256: string }>;
for (const [path, row] of Object.entries(nativeManifest)) {
  assert(path.endsWith(".rs"));
  assert.equal(digest(entry(full, "tree/" + path)), row.base, `native overlay base: ${path}`);
  assert.equal(digest(entry(native, "tree/" + path)), row.sha256, `native overlay target: ${path}`);
}
const raceBases = Object.fromEntries(decoder.decode(entry(race, "manifest.txt")).trim().split("\n").map(line => { const [key, label, hash, extra] = line.split(" "); assert(key && label === "base" && hash && extra === undefined); return [key, hash]; }));
for (const [suffix, name, key] of [
  ["🧷️actor-reservation/📬️range-ingress/🟦️.ts", "range-ingress.ts", "range"],
  ["🧷️actor-reservation/🎯️action-dispatch/🟦️.ts", "action-dispatch.ts", "action"],
] as const) {
  const found = [...source.entries()].filter(([path]) => path.endsWith(suffix)); assert.equal(found.length, 1);
  const [file, value] = found[0]!; assert.equal(digest(value.after), raceBases[key], `race base: ${suffix}`);
  source.set(file, { before: value.before, after: decoder.decode(entry(race, name)) });
}
console.log("Draw overlay preflight", JSON.stringify({ staged: integrityCount, browserSources: source.size, paired: pairedCount, nativeDeltasVerified: Object.keys(nativeManifest).length, livePublication: false, nativeControlsEnabled: false }));
if (mode === "--check") process.exit(0);
const testCache = process.env.DRAW_VIRTUAL_CACHE_DIRECTORY;
assert(testCache && isAbsolute(testCache) && resolve(testCache) === testCache, "test-owned Vite cache directory required");
const missing = new Map([...source.entries()].filter(([, value]) => value.before === null));
const prefix = "\0draw-verified-range:";
const virtual = new Map([...missing.keys()].map(file => [prefix + file, file]));
const config = resolve(workspace, "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🏗️builder/🌐️vite/🟦️.ts");
const { createServer, transformWithEsbuild } = await import(resolve(workspace, "node_modules/vite/dist/node/index.js"));
const loaded = new Set<string>();
const server = await createServer({
  configFile: config, configLoader: "native", mode: "prototype", cacheDir: testCache,
  server: { host: "127.0.0.1", port, strictPort: true, hmr: false }, clearScreen: false,
  plugins: [{
    name: "draw-verified-virtual-overlay", enforce: "pre",
    resolveId(specifier: string, importer?: string) {
      const parent = importer?.startsWith(prefix) ? virtual.get(importer) : importer?.split("?", 1)[0];
      if (!specifier.startsWith(".") && !isAbsolute(specifier)) return null;
      const path = isAbsolute(specifier) ? resolve(specifier) : parent ? resolve(dirname(parent), specifier) : "";
      for (const candidate of [path, path + ".ts", path + ".tsx", path + ".json", resolve(path, "index.ts")]) {
        if (missing.has(candidate)) return prefix + candidate;
        if (importer?.startsWith(prefix) && existsSync(candidate)) return candidate;
      }
      return null;
    },
    async load(id: string) {
      const file = virtual.get(id); if (!file) return null;
      const value = missing.get(file)!;
      if (!loaded.has(file)) { loaded.add(file); console.log("Draw virtual", JSON.stringify({ file: relative(workspace, file), sha256: digest(value.after) })); }
      if (file.endsWith(".json")) return { code: "export default " + value.after, map: null };
      return await transformWithEsbuild(value.after, file, { loader: file.endsWith(".tsx") ? "tsx" : "ts" });
    },
    transform(text: string, id: string) {
      if (id.startsWith(prefix)) return null;
      const file = id.split("?", 1)[0]!, value = source.get(file); if (!value) return null;
      assert(value.before !== null); assert.equal(digest(text), value.before, `Vite received changed source: ${relative(workspace, file)}`);
      if (!loaded.has(file)) { loaded.add(file); console.log("Draw overlay", JSON.stringify({ file: relative(workspace, file), sha256: digest(value.after) })); }
      return { code: value.after, map: null };
    },
  }],
});
await server.listen(); server.printUrls();
