import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { verifyPackedCadCore } from "./cad-packed-core.mjs";
import fixture from "./cad-packed-core-cases.json" with { type: "json" };

const release = "f0123456789a";
const plain = Buffer.from(fixture.wasmHex, "hex");
const gzip = gzipSync(plain);
const hash = data => createHash("sha256").update(data).digest("hex");

for (const row of fixture.cases) {
  test(row.name, async () => {
    const parent = join(import.meta.dirname, "../🗑️generated");
    await mkdir(parent, { recursive: true });
    const root = await mkdtemp(join(parent, "kc-"));
    const write = async (path, bytes) => {
      const file = join(root, path.slice(1));
      await mkdir(dirname(file), { recursive: true });
      await writeFile(file, bytes);
    };
    try {
      const rawCore = `/r/${release}/🔌️plugin-modules/📐️cad/semio_hub_cad_component.core.wasm`;
      const encoded = row.format === "gzip";
      const route = rawCore + (encoded ? ".gz.bin" : "");
      const manifest = { release, files: [] };
      const receipt = { release, files: [] };
      const rawSha = fixture.sha256;
      if (row.split) {
        const parts = [];
        for (const chunk of [gzip.subarray(0, 7), gzip.subarray(7)]) {
          const path = `/r/${release}/semio-parts/${hash(chunk)}.gzpart`;
          await write(path, chunk);
          parts.push({ path, bytes: chunk.length });
        }
        const file = { path: route, load: row.mutation === "load" ? "on-demand" : "startup",
          sha256: row.mutation === "hash" ? "a".repeat(64) : hash(encoded ? gzip : plain),
          bytes: encoded ? gzip.length : plain.length,
          type: encoded ? "application/octet-stream" : "application/wasm", parts };
        if (encoded && row.mutation !== "encoding") file.encoding = "identity";
        manifest.files.push(file);
        if (row.mutation === "duplicate") manifest.files.push({ ...file, path: rawCore });
        if (row.mutation === "part") await write(parts[0].path, Buffer.alloc(parts[0].bytes));
      } else {
        await write(route, gzip);
        receipt.files.push({ path: route.slice(1), sha256: row.mutation === "receipt" ? "b".repeat(64) : hash(gzip), bytes: gzip.length });
      }
      const result = verifyPackedCadCore(root, manifest, receipt, row.mutation === "pin" ? "0".repeat(64) : rawSha);
      if (row.valid) {
        const checked = await result;
        assert.equal(checked.sha256, rawSha);
        assert.equal(checked.payloads.length, row.split ? 2 : 1);
      } else {
        await assert.rejects(result);
      }
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
}
