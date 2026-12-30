import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { inspectLiteralAssetGraphV1 } from "./asset-graph.ts";
import { serveFlowSiteV1 } from "./serve.ts";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import fixture from "./asset-graph.json";
import schema from "./asset-graph.schema.json";

test("the neutral graph conforms to its schema", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
});

test("the pinned HTTP graph distinguishes literal edges, unknown imports and missing or changed files", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated", "asset-graph-tests");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "fixture-"));
  try {
    const entries = await Promise.all(Object.entries(fixture.files).map(async ([path, value]) => {
      const file = join(root, path), bytes = Buffer.from(value); await mkdir(dirname(file), { recursive: true }); await writeFile(file, bytes);
      return { path, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
    }));
    const server = await serveFlowSiteV1(root, 0, new Map(entries.map(row => [row.path, row.sha256])));
    try {
      const ok = await inspectLiteralAssetGraphV1(server.origin, fixture.release, entries);
      expect(ok.literalGraphPassed).toBe(true);
      expect(ok.modules.length).toBe(fixture.expected.modules);
      expect(ok.edges.length).toBe(fixture.expected.edges);
      expect(ok.edges.map(edge => edge.kind).sort()).toEqual(["dynamic", "static"]);
      expect(ok.unresolvedDynamic.length).toBe(fixture.expected.unresolvedDynamic);
      expect(ok.modules.some(path => path.endsWith(".wasm"))).toBe(false);
      expect(ok.directWasmHttpStatus).toBe("passed");
      expect(ok.directWasm).toEqual([`r/${fixture.release}/engine.wasm`]);
      const noWasm = await inspectLiteralAssetGraphV1(server.origin, fixture.release, entries.filter(row => !row.path.endsWith(".wasm")));
      expect(noWasm.directWasmHttpStatus).toBe("none-listed");
      const missing = await inspectLiteralAssetGraphV1(server.origin, fixture.release, entries.filter(row => !row.path.endsWith("chunk.js")));
      expect(missing.literalGraphPassed).toBe(false);
      expect(missing.failures.join(" ")).toContain("Not in candidate receipt");
      await writeFile(join(root, `r/${fixture.release}/assets/lazy.js`), "export const modified = 3;");
      const modified = await inspectLiteralAssetGraphV1(server.origin, fixture.release, entries);
      expect(modified.literalGraphPassed).toBe(false);
      expect(modified.failures.join(" ")).toContain("HTTP 500");
    } finally { await server.close(); }
  } finally { await rm(root, { recursive: true, force: true }); }
}, 30000);

test("the real candidate reader pins the release receipt before graph inspection", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated", "asset-graph-tests"); await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "receipt-"));
  const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
  try {
    const raw = Object.entries(fixture.files).filter(([path]) => path.startsWith(`r/${fixture.release}/`)).map(([path, text]) => ({ path: path.slice(`r/${fixture.release}/`.length), bytes: Buffer.byteLength(text), sha256: hash(text) })).sort((a, b) => a.path < b.path ? -1 : 1);
    const release = hash(JSON.stringify({ version: 1, files: raw }, null, 1) + "\n").slice(0, 12);
    const rows = await Promise.all(Object.entries(fixture.files).map(async ([name, original]) => {
      const path = name.replace(fixture.release, release), text = original.replaceAll(fixture.release, release), bytes = Buffer.from(text);
      await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), bytes);
      return { path, bytes: bytes.length, sha256: hash(bytes) };
    }));
    rows.sort((a, b) => a.path < b.path ? -1 : 1);
    const receipt = JSON.stringify({ version: 1, assetReleases: [release], files: rows }, null, 1) + "\n";
    await writeFile(join(root, SITE_MANIFEST), receipt);
    const pin = hash(receipt), checked = await readSitePromotionCandidateV1(root, pin);
    expect(checked.release).toBe(release);
    const server = await serveFlowSiteV1(root, 0, new Map(checked.files.map(row => [row.path, row.sha256])));
    try { expect((await inspectLiteralAssetGraphV1(server.origin, release, checked.files)).literalGraphPassed).toBe(true); }
    finally { await server.close(); }
    await expect(readSitePromotionCandidateV1(root, "0".repeat(64))).rejects.toThrow();
    await writeFile(join(root, `r/${release}/assets/chunk.js`), "modified");
    await expect(readSitePromotionCandidateV1(root, pin)).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
}, 30000);
