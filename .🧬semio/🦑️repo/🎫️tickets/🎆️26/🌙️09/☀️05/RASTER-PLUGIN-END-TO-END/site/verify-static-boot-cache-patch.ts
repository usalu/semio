/** 📦️ Verifies the emitted static routes keep bounded optional cache writes off the data path. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";

const root = resolve(process.argv[2]!);
const packRoot = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack");
const { packStaticSite } = await import(pathToFileURL(join(packRoot, "🟦️.ts")).href);
const fixture = JSON.parse(await readFile(join(packRoot, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
const scratch = await mkdtemp(fileURLToPath(new URL("../🗑️generated/cache-packed-", import.meta.url)));
const source = join(scratch, "source"), output = join(scratch, "site");
const origin = "https://fixture.invalid";
const active = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>(), queued = Promise.withResolvers<void>();
let timer: ReturnType<typeof setTimeout> | undefined;
try {
  const put = async (path: string, value: Uint8Array | string) => {
    const file = join(source, path);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, value);
  };
  const expected = new Uint8Array(await new Response(new Blob([Buffer.from(fixture.program, "hex")]).stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer());
  await put("index.html", `<html><body><script type="module" src="${fixture.entry}"></script></body></html>`);
  await put(fixture.entry.slice(1), "globalThis.fixtureEntry = true;");
  await put(fixture.core, expected);
  const manifest = await packStaticSite({ source, out: output, splitAboveBytes: 1, partBytes: Math.ceil(expected.length / 2) });
  const file = manifest.files.find((row: { path: string }) => row.path === "/" + fixture.core);
  assert.equal(file?.parts.length, 2);
  assert.match(await readFile(join(output, "semio-boot.js"), "utf8"), /function runCachePart\(/u);
  const cached: Uint8Array[] = [];
  const scope = {
    location: new URL(origin), URL, Request, Response, Headers, AbortController, AbortSignal, ReadableStream, DecompressionStream, Blob, Uint8Array, crypto: globalThis.crypto,
    caches: { open: async () => ({ match: async () => undefined, put: async (_key: string, body: Response) => {
      if (!cached.length) {
        const bytes = new Uint8Array(await body.arrayBuffer());
        cached.push(bytes);
        active.resolve();
        await finish.promise;
      } else {
        cached.push(new Uint8Array(await body.arrayBuffer()));
        queued.resolve();
      }
    } }) },
    fetch: async (target: string) => new Response(await readFile(join(output, new URL(target, origin).pathname.slice(1)))),
  };
  runInNewContext(await readFile(join(output, fixture.entry.slice(1)), "utf8"), scope);
  const limit = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error("Packed cache witness timed out")), 3000);
  });
  const [delivered] = await Promise.race([
    Promise.all([scope.fetch(origin + file.path).then(async response => new Uint8Array(await response.arrayBuffer())), active.promise]), limit,
  ]);
  assert.deepEqual(delivered, expected);
  assert.equal(cached.length, 1);
  finish.resolve();
  await Promise.race([queued.promise, limit]);
  assert.deepEqual(Buffer.concat(cached), Buffer.from(expected));
  console.log("Generated boot and entry carry the bounded cache owner; both exact parts warmed after uninterrupted delivery.");
} finally {
  finish.resolve();
  clearTimeout(timer);
  await rm(scratch, { recursive: true, force: true });
}
