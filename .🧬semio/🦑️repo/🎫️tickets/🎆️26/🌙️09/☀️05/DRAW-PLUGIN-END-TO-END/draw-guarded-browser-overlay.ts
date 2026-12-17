/** 🌉️ Serves a guarded source overlay with the ordinary Draw browser configuration. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { isAbsolute, join, relative, resolve } from "node:path";

const [stagePath, rawPort] = Bun.argv.slice(2);
const port = Number(rawPort);
assert(stagePath && Number.isSafeInteger(port) && port > 0 && port <= 65535);
const workspace = process.cwd();
const stage = resolve(stagePath);
const manifest = JSON.parse(await readFile(join(stage, "stage.json"), "utf8")) as { version: number; bases: Record<string, string>; deletes: string[] };
assert(manifest.version === 1 && manifest.deletes.length === 0);
const sources = new Map<string, { before: string; after: string }>();
const digest = (source: string) => new Bun.CryptoHasher("sha256").update(source).digest("hex");
for (const [path, base] of Object.entries(manifest.bases)) {
  assert(!isAbsolute(path) && !path.includes("..") && /\.tsx?$/u.test(path) && /^[a-f0-9]{64}$/u.test(base));
  const live = resolve(workspace, path);
  const current = await readFile(live, "utf8");
  assert.equal(digest(current), base, `Source changed since staging: ${path}`);
  const after = await readFile(join(stage, "tree", path), "utf8");
  sources.set(live, { before: base, after });
}
assert(sources.size > 0);
const loaded = new Set<string>();
const config = join(workspace, "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🏗️builder/🌐️vite/🟦️.ts");
const { createServer } = await import(join(workspace, "node_modules/vite/dist/node/index.js"));
const server = await createServer({
  configFile: config,
  configLoader: "native",
  mode: "prototype",
  server: { host: "127.0.0.1", port, strictPort: true, hmr: false },
  clearScreen: false,
  plugins: [{
    name: "draw-guarded-source-overlay",
    enforce: "pre",
    transform(source: string, id: string) {
      const file = id.split("?", 1)[0]!;
      const entry = sources.get(file);
      if (!entry) return null;
      assert.equal(digest(source), entry.before, `Vite received changed source: ${relative(workspace, file)}`);
      if (!loaded.has(file)) {
        loaded.add(file);
        console.log("Draw overlay", JSON.stringify({ file: relative(workspace, file), sha256: digest(entry.after) }));
      }
      return { code: entry.after, map: null };
    },
  }],
});
await server.listen();
server.printUrls();
