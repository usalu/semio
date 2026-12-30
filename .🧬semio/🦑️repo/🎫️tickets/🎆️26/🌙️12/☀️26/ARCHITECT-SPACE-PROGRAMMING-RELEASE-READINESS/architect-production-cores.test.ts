import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { stageKeyDigestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { requireOptimizedArchitectCoresV1 } from "./architect-production-cores.ts";
import fixture from "./architect-production-cores.json" with { type: "json" };

const hash = (value: string) => createHash("sha256").update(value).digest("hex");
const transpileKey = { stage: "transpile", schemaVersion: 3, inputs: { component: fixture.wasmSha256 }, tools: { base: fixture.base } };
const core = { path: fixture.base + ".core.wasm", bytes: Buffer.byteLength(fixture.raw), sha256: hash(fixture.raw) };
const optimizeKey = { stage: "optimize", schemaVersion: 2, inputs: { core: core.sha256 }, tools: {} };
const optimized = { path: "core.wasm", bytes: Buffer.byteLength(fixture.optimized), sha256: hash(fixture.optimized) };
const applied = {
  version: 1, profile: "release", optimization: "applied", componentReceiptSha256: hash(fixture.componentReceipt),
  rawComponentSha256: fixture.wasmSha256, strippedComponentSha256: fixture.wasmSha256,
  transpile: { key: transpileKey, digest: stageKeyDigestV1(transpileKey), files: [core] },
  optimized: [{ core: core.path, observation: { key: optimizeKey, digest: stageKeyDigestV1(optimizeKey), files: [optimized] } }],
};

test("a production cohort contains exactly the independently packed optimized bytes from its bound release receipt", async () => {
  const root = await mkdtemp(join(import.meta.dir, "🗑️generated", "op-"));
  const file = core.path + ".gz.bin";
  const verify = (receipt: unknown, paths: readonly string[] = [file], componentReceipt = fixture.componentReceipt) =>
    requireOptimizedArchitectCoresV1(root, paths, receipt, Buffer.from(componentReceipt), fixture.wasmSha256);
  try {
    await writeFile(join(root, file), gzipSync(Buffer.from(fixture.optimized)));
    await expect(verify(applied)).resolves.toBeUndefined();
    await expect(verify({ ...applied, optimization: "omitted", optimized: [] })).rejects.toThrow("optimization");
    await expect(verify(applied, [file, fixture.base + ".core2.wasm.gz.bin"])).rejects.toThrow("coverage");
    await expect(verify(applied, [], fixture.componentReceipt + "\n")).rejects.toThrow("receipt");
    await writeFile(join(root, file), gzipSync(Buffer.from(fixture.raw)));
    await expect(verify(applied)).rejects.toThrow("core");
  } finally { await rm(root, { force: true, recursive: true }); }
});
