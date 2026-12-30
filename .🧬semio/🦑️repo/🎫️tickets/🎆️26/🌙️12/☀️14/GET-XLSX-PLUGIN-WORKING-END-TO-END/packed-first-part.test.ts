/** 🗜️ Test-first law for the production packed-site contract. */
import { afterAll, test, expect } from "bun:test";
import { randomBytes, createHash } from "node:crypto";
import { mkdir, readFile, rm } from "node:fs/promises";
import { resolve, join } from "node:path";
import { gzipSync, gunzipSync } from "node:zlib";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/first-part.json";

const root = resolve(import.meta.dir, "../../../../../../..");
const packed = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed");
const { packStaticSite, PACKED_SITE_POLICY_V1: policy } = await import(join(packed, "🟦️.ts"));
const { createPackedCoreLoaderV1 } = await import(join(packed, "📥️loader/🟦️.ts"));
const generated = join(import.meta.dir, "🗑️generated/first-part-law");
afterAll(async () => { await rm(generated, { recursive: true, force: true }); });
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const leb = (value: number) => { const out = []; do { let byte = value & 127; value = Math.floor(value / 128); if (value) byte |= 128; out.push(byte); } while (value); return Buffer.from(out); };
const module = (length: number) => Buffer.concat([Buffer.from(fixture.moduleHex, "hex"), Buffer.from([0]), leb(length + 2), Buffer.from([1, 120]), randomBytes(length)]);
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const generate = async (name: string, padding: number, partBytes: number, supplied?: Buffer) => {
  const directory = join(generated, name), originalPath = join(generated, name + ".original");
  await rm(directory, { recursive: true, force: true }); await mkdir(directory, { recursive: true });
  const original = supplied ?? module(padding); await Bun.write(originalPath, original); await Bun.write(join(directory, "answer.core.wasm"), original);
  await packStaticSite(directory, { partBytes, minimumPackedBytes: 1 });
  const manifest = await Bun.file(join(directory, policy.manifestFile)).json();
  const entry = manifest.files[0];
  const parts: Buffer[] = await Promise.all(entry.parts.map((part: {path: string}) => readFile(join(directory, part.path))));
  expect(Buffer.concat(parts)).toEqual(gzipSync(original, { level: 9 }));
  expect(gunzipSync(Buffer.concat(parts))).toEqual(original);
  expect(entry.sha256).toBe(digest(original));
  for (const [index, bytes] of parts.entries()) { expect(bytes.length).toBe(entry.parts[index].bytes); expect(digest(bytes)).toBe(entry.parts[index].sha256); expect(bytes.length).toBeLessThanOrEqual(partBytes); }
  expect(((await WebAssembly.instantiate(original)).instance.exports.ans as () => number)()).toBe(fixture.result);
  const child = Bun.spawn([python, join(import.meta.dir, "packed-first-part-oracle.py"), join(packed, "🧪️tests/first-part.json"), join(packed, "🧪️tests/first-part.schema.json"), join(directory, policy.manifestFile), originalPath], { stdout: "inherit", stderr: "inherit" });
  expect(await child.exited).toBe(0);
  return { directory, original, entry, parts };
};

test("the release policy admits a 1 MiB first part", () => {
  expect(policy.firstPartBytes).toBe(fixture.policy.firstPartBytes);
  expect(policy.partBytes).toBe(fixture.policy.partBytes);
});
for (const row of fixture.cases) test(row.name, async () => {
  const { entry, parts } = await generate(row.name, row.paddingBytes, row.partBytes);
  if (row.expectedParts !== undefined) expect(parts.length).toBe(row.expectedParts);
  if (row.expectedFirst !== undefined) { expect(parts.length).toBeGreaterThan(1); expect(parts[0]!.length).toBe(row.expectedFirst); }
  expect(entry.encodedBytes).toBe(parts.reduce((sum, bytes) => sum + bytes.length, 0));
}, 60_000);

test("exact encoded part limit stays whole and one byte above is split", async () => {
  const original = module(fixture.boundaryPaddingBytes);
  const encoded = gzipSync(original, { level: 9 }).length;
  expect(encoded).toBeGreaterThan(fixture.policy.firstPartBytes);
  const equal = await generate("boundary-equal", 0, encoded, original);
  expect(equal.parts.length).toBe(1);
  const over = await generate("boundary-over", 0, encoded - 1, original);
  expect(over.parts.length).toBe(2);
  expect(over.parts[0]!.length).toBe(fixture.policy.firstPartBytes);
}, 60_000);

test("the real loader emits verified first-part data before a held later part", async () => {
  const { directory, parts } = await generate("early-stream", 8912896, fixture.policy.partBytes);
  let release!: () => void, delivered = false, firstBytes = 0;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const server = Bun.serve({ port: 0, async fetch(request) {
    const path = decodeURIComponent(new URL(request.url).pathname).slice(1);
    if (path.endsWith(".gz.001")) { await gate; delivered = true; }
    const file = Bun.file(join(directory, path));
    return await file.exists() ? new Response(file) : new Response("missing", { status: 404 });
  } });
  const loader = createPackedCoreLoaderV1({ ...policy, retryDelayMs: 1 }, "first-part-law");
  let ready!: () => void;
  const observed = new Promise<void>(resolve => { ready = resolve; });
  const compiling = loader.load(server.url.href + "answer.core.wasm", async (response: Response) => {
    const reader = response.body!.getReader(), first = await reader.read();
    firstBytes = first.value?.length ?? 0; ready(); await gate;
    const chunks = first.value ? [first.value] : [];
    while (true) { const next = await reader.read(); if (next.done) break; chunks.push(next.value); }
    return WebAssembly.compile(Buffer.concat(chunks));
  });
  try {
    await Promise.race([observed, new Promise((_, reject) => setTimeout(() => reject(Error("first verified part did not reach compiler")), 4000))]);
    expect(firstBytes).toBeGreaterThan(0); expect(delivered).toBe(false); expect(parts[0]!.length).toBe(fixture.policy.firstPartBytes);
    release(); const wasm = await compiling; expect(((await WebAssembly.instantiate(wasm!)).exports.ans as () => number)()).toBe(fixture.result);
  } finally { release(); await compiling.catch(() => undefined); server.stop(true); }
}, 60_000);

test("corrupt first-part bytes never reach the compiler", async () => {
  const { directory, parts } = await generate("corrupt-first", 8912896, fixture.policy.partBytes);
  const damaged = Buffer.from(parts[0]!); damaged[0] = damaged[0]! ^ 1;
  let firstBytes = 0;
  const server = Bun.serve({ port: 0, async fetch(request) {
    const path = decodeURIComponent(new URL(request.url).pathname).slice(1);
    if (path.endsWith(".gz.000")) return new Response(damaged);
    const file = Bun.file(join(directory, path));
    return await file.exists() ? new Response(file) : new Response("missing", { status: 404 });
  } });
  const loader = createPackedCoreLoaderV1({ ...policy, retryDelayMs: 1 }, "first-part-corrupt-law");
  try {
    await expect(loader.load(server.url.href + "answer.core.wasm", async (response: Response) => {
      const reader = response.body!.getReader();
      while (true) { const next = await reader.read(); if (next.done) break; firstBytes += next.value.length; }
      throw Error("corrupt input unexpectedly reached completion");
    })).rejects.toMatchObject({ code: "corrupt" });
    expect(firstBytes).toBe(0);
  } finally { server.stop(true); }
}, 60_000);
