import assert from "node:assert/strict";
import { sha256 } from "@noble/hashes/sha2.js";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "bun:test";
import { servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import fixture from "./wfc-packed-custody-cases.json" with { type: "json" };

test("only bytes covered by the required receipt pin are served", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "t-"));
  const digest = (value: string) => Buffer.from(sha256(new TextEncoder().encode(value))).toString("hex");
  const files = Object.entries({ "index.html": fixture.index, [fixture.assetPath]: fixture.original });
  const receipt = JSON.stringify({ version: 1, files: files.map(([path, value]) => ({ path, bytes: Buffer.byteLength(value), sha256: digest(value) })) });
  const pin = digest(receipt);
  const served = async (origin: string, path: string) => {
    const response = await fetch(new URL(path, origin));
    return { status: response.status, body: await response.text() };
  };
  try {
    await Promise.all([...files, [".semio-site.json", receipt], [fixture.unlistedPath, fixture.unlisted]].map(([path, value]) => writeFile(join(root, path!), value!)));
    await assert.rejects(servePackedSiteV1(root, ""), /pin/i);
    await assert.rejects(servePackedSiteV1(root, "0".repeat(64)), /digest/i);
    const site = await servePackedSiteV1(root, pin);
    try {
      assert.deepEqual(await served(site.origin, fixture.assetPath), fixture.expected.before);
      await writeFile(join(root, fixture.assetPath), fixture.replacement);
      assert.deepEqual(await served(site.origin, fixture.assetPath), fixture.expected.after);
      assert.equal((await served(site.origin, fixture.unlistedPath)).status, fixture.expected.unlisted.status);
      await assert.rejects(servePackedSiteV1(root, pin), /file digest changed/i);
    } finally { await site.close(); }
  } finally { await rm(root, { force: true, recursive: true }); }
});
