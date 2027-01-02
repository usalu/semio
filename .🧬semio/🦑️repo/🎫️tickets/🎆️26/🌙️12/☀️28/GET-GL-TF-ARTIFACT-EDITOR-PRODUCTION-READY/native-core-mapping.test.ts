import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import fixture from "./native-core-mapping.json";
import { verifyNativeViteCoresV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧬️core-binding/🟦️.ts";
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
test("held Vite native core mapping is complete and byte exact", async () => {
  const root = await mkdtemp(join(import.meta.dir, "🗑️generated/core-map-"));
  try { for (const row of fixture.cases) {
    const bytes = Buffer.from([0,97,115,109,1,0,0,0]), directory = "🔺️sample", file = "component.core.wasm";
    const raw = `🔌️plugin-modules/${directory}/${file}`, path = row.encoding === "raw" ? raw : row.encoding === "hashed" ? raw.slice(0,-5) + "-" + digest(bytes).slice(0,16) + ".wasm.gz.bin" : raw + ".gz.bin";
    const data = row.encoding === "raw" ? bytes : gzipSync(row.encoding === "wrong" ? Buffer.from("wrong") : row.encoding === "oversized" ? Buffer.concat([bytes,bytes]) : bytes);
    await mkdir(join(root, `🔌️plugin-modules/${directory}`), { recursive: true }); await writeFile(join(root,path),data);
    const files = row.encoding === "missing" ? [] : [path];
    if (row.encoding === "extra") { const extra = `🔌️plugin-modules/${directory}/other.core.wasm`; await writeFile(join(root,extra),bytes); files.push(extra); }
    const observations = [{ pluginId:"sample", directory, file, bytes:bytes.length, sha256:digest(bytes) }];
    if (row.encoding === "duplicate") observations.push(observations[0]!);
    const sizes = Object.fromEntries(files.map(x => [x, x === path ? data.length : bytes.length]));
    const hashes = Object.fromEntries(files.map(x => [x, x === path ? digest(data) : digest(bytes)]));
    if (row.encoding === "bad-digest") hashes[path] = "0".repeat(64);
    const action = () => verifyNativeViteCoresV1({root,files,fileBytes:sizes,fileDigests:hashes},observations);
    if (row.accepted) expect(await action()).toEqual([{path,bytes:bytes.length,sha256:digest(bytes)}]); else await expect(action()).rejects.toThrow();
  } } finally { await rm(root,{recursive:true,force:true}); }
});
