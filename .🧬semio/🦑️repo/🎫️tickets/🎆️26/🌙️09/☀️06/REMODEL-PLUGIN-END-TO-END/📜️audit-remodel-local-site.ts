/** 🔎️ Compares a pinned local-site candidate to a separately authenticated native core. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { join } from "node:path";
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { readSitePromotionCandidateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import siteSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };

const corePath = "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin";
const bridgePath = "🔌️plugin-modules/📸️remodel/🌉️bridge.js";
const workerPrefix = "🔌️plugin-modules/🧵️shard/";
const maxBytes = 1_000_000_000;
const digest = () => createHash("sha256");
const hex = /^[0-9a-f]{64}$/u;
type Row = { path: string; bytes: number; sha256: string };

async function inventory(root: string, prefix = ""): Promise<string[]> {
  const rows: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    const path = prefix ? prefix + "/" + entry.name : entry.name;
    if (entry.isDirectory()) rows.push(...await inventory(root, path));
    else if (entry.isFile()) rows.push(path);
    else throw Error(`Non-regular candidate entry: ${path}`);
  }
  return rows.sort();
}

async function fingerprint(path: string): Promise<{ bytes: number; sha256: string }> {
  const hash = digest(); let bytes = 0;
  for await (const chunk of createReadStream(path)) { bytes += chunk.length; if (bytes > maxBytes) throw Error("Native core exceeds audit limit"); hash.update(chunk); }
  return { bytes, sha256: hash.digest("hex") };
}

/** 📍️ Binds the audited native core to the exact candidate roster used for browser responses. */
export async function inspectLocalSiteV1(candidate: string, receiptSha256: string, nativeCore: string) {
  const root = await realpath(candidate), native = await realpath(nativeCore);
  if (!(await lstat(native)).isFile()) throw Error("Native core must be a regular file");
  const first = await readSitePromotionCandidateV1(root, receiptSha256);
  if (first.release !== undefined) throw Error("Unversioned static-local candidate required");
  const roster = new Map<string, Row>(first.files.map(row => [row.path, row]));
  const expectedPaths = [...roster.keys(), ".semio-site.json"].sort();
  if (JSON.stringify(await inventory(root)) !== JSON.stringify(expectedPaths)) throw Error("Candidate roster differs from pinned receipt");
  const bridge = roster.get(bridgePath), workers = first.files.filter(row => row.path.startsWith(workerPrefix) && /\.m?js$/u.test(row.path)), runtimeManifest = roster.get("semio-site.json");
  if (!bridge || !workers.length || !runtimeManifest) throw Error("Missing bridge, shard worker or local manifest");
  const manifest: unknown = JSON.parse(await readFile(join(root, "semio-site.json"), "utf8"));
  if (!manifest || typeof manifest !== "object" || !Array.isArray((manifest as any).files) || (manifest as any).version !== 1) throw Error("Invalid local manifest");
  const rows = (manifest as { files: any[] }).files.filter(row => typeof row?.path === "string" && decodeURIComponent(row.path) === "/" + corePath);
  if (rows.length > 1 || (rows.length && roster.has(corePath))) throw Error("Ambiguous core route");
  const original = await fingerprint(native), encodedHash = digest(); let encodedBytes = 0;
  let format: "gzip" | "split-gzip" = "gzip";
  let recoveryPath = "/" + corePath;
  const chunks = async function* (): AsyncGenerator<Buffer> {
    if (!rows.length) {
      if (!roster.has(corePath)) throw Error("Core missing from receipt");
      for await (const chunk of createReadStream(join(root, corePath))) { encodedBytes += chunk.length; encodedHash.update(chunk); yield chunk; }
      return;
    }
    format = "split-gzip";
    const row = rows[0];
    if (row.type !== "application/octet-stream" || row.encoding !== "identity" || !Number.isSafeInteger(row.bytes) || row.bytes < 1 || row.bytes > maxBytes || !hex.test(row.sha256) || !Array.isArray(row.parts) || !row.parts.length) throw Error("Invalid split core descriptor");
    recoveryPath = row.parts[0]?.path;
    for (const part of row.parts) {
      const match = typeof part?.path === "string" ? /^\/semio-parts\/([0-9a-f]{64})\.gzpart$/u.exec(part.path) : null;
      if (!match || !Number.isSafeInteger(part.bytes) || part.bytes < 1 || part.bytes > 20 * 1024 * 1024) throw Error("Invalid split part descriptor");
      const path = part.path.slice(1), held = roster.get(path);
      if (!held || held.bytes !== part.bytes || held.sha256 !== match[1]) throw Error("Part differs from pinned roster or address");
      const hash = digest(); let bytes = 0;
      for await (const chunk of createReadStream(join(root, path))) { bytes += chunk.length; encodedBytes += chunk.length; hash.update(chunk); encodedHash.update(chunk); yield chunk; }
      if (bytes !== part.bytes || hash.digest("hex") !== match[1]) throw Error("Split part identity mismatch");
    }
    if (encodedBytes !== row.bytes || encodedHash.digest("hex") !== row.sha256) throw Error("Encoded core identity mismatch");
  };
  const decoded = digest(); let decodedBytes = 0;
  await pipeline(Readable.from(chunks()), createGunzip(), new Transform({ transform(chunk, _encoding, done) { decodedBytes += chunk.length; if (decodedBytes > maxBytes || decodedBytes > original.bytes) return done(Error("Decoded core exceeds comparison extent")); decoded.update(chunk); done(null, chunk); } }), new Writable({ write(_chunk, _encoding, done) { done(); } }));
  const sha256 = decoded.digest("hex");
  if (decodedBytes !== original.bytes || sha256 !== original.sha256) throw Error("Decoded core differs from native comparison input");
  const second = await readSitePromotionCandidateV1(root, receiptSha256);
  if (JSON.stringify(first) !== JSON.stringify(second) || JSON.stringify(await inventory(root)) !== JSON.stringify(expectedPaths) || JSON.stringify(await fingerprint(native)) !== JSON.stringify(original)) throw Error("Candidate or native comparison input changed during audit");
  const receiptPath = ".semio-site.json";
  const receipt = { path: receiptPath, bytes: (await lstat(join(root, receiptPath))).size, sha256: receiptSha256 };
  const maxFileBytes = siteSchema["x-semio-host-limits"].maxFileBytes;
  const files = [...first.files, receipt];
  if (files.some(file => file.bytes > maxFileBytes)) throw Error("Candidate response exceeds the static host file limit");
  const audit = { candidateReceiptSha256: receiptSha256, runtimeManifestSha256: runtimeManifest.sha256, core: { path: corePath, format, bytes: decodedBytes, sha256, encodedBytes, recoveryPath }, bridge, workers, limitation: "Comparison only; native provenance, browser execution and MIME are not verified." };
  return { audit, files };
}

/** 🧾️ Reads the serializable site and independently authenticated native-core comparison. */
export async function auditLocalSiteV1(candidate: string, receiptSha256: string, nativeCore: string) {
  return (await inspectLocalSiteV1(candidate, receiptSha256, nativeCore)).audit;
}

if (import.meta.main) {
  const [candidate, pin, native, report] = process.argv.slice(2);
  if (!candidate || !pin || !native || !report || process.argv.length !== 6) throw Error("usage: audit-remodel-local-site.ts <candidate> <receipt-sha256> <authenticated-native-core> <report>");
  const result = await auditLocalSiteV1(candidate, pin, native);
  await Bun.write(report, JSON.stringify(result, null, 2) + "\n");
  console.log(JSON.stringify(result));
}
