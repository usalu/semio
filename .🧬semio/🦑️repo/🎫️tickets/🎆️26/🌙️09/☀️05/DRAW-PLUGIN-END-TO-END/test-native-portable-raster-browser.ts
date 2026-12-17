/** 🧪️ Captures actual browser portable archive bytes with an independent BLAKE3 page oracle. */
import assert from "node:assert/strict";
import { join } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import example from "./portable-native-wire.json" with { type: "json" };
import schema from "./portable-native-wire.schema.json" with { type: "json" };
import Ajv from "ajv";
const validate = new Ajv().compile(schema);
assert(validate(example), JSON.stringify(validate.errors));

const workspace = new URL("../../../../../../../", import.meta.url);
const base = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/", workspace);
const { stagePortableArchive } = await import(new URL("🟦️.ts", base).href);
const { encodeArchiveExportRoster, decodeArchiveExportRoster } = await import(new URL("📤️export-roster/🟦️.ts", base).href);
const output = join(import.meta.dir, "🗑️generated", "native-snapshot-scope");
const first = new Uint8Array(await Bun.file(join(output, "root.spb")).arrayBuffer());
const second = new Uint8Array(await Bun.file(join(output, "next.spb")).arrayBuffer());
const root = Buffer.from(blake3(first)).toString("hex");
const next = Buffer.from(blake3(second)).toString("hex");
const roots = [{ version: 1, root, size: example.raster.size, pages: example.raster.pages }];
const roster = encodeArchiveExportRoster(roots);
assert.deepEqual(decodeArchiveExportRoster(roster), roots);
const parent_pack = new Uint8Array(example.pack.length).map((_, index) => (index * example.pack.byteStride) & 255);
const parent_spr = Uint8Array.from(example.history);
const canonical = encodeDocumentArchiveBytes({ parent_pack, parent_spr, members: [] });
assert.deepEqual(decodeDocumentArchiveBytes(canonical), { parent_pack, parent_spr, members: [] });
const chunks: Uint8Array[] = [];
const signal = new AbortController().signal;
await stagePortableArchive({
  size: canonical.length,
  current: () => true,
  async read(start: number, length: number) { return canonical.subarray(start, start + length); },
}, roots, {
  async get(hash: string) { return hash === root ? first : hash === next ? second : undefined; },
  async put() { throw Error("export cannot write a page"); },
}, signal, async (chunk: Uint8Array) => { chunks.push(chunk.slice()); });
await Bun.write(join(output, "portable.canonical"), canonical);
await Bun.write(join(output, "portable.roster"), roster);
await Bun.write(join(output, "portable.browser"), Buffer.concat(chunks));
console.log("Prepared portable archive fixture with", canonical.length, "candidate bytes and 2 verified pages");
