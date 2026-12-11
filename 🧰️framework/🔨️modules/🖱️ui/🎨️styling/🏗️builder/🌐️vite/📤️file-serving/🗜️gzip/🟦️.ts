/** 🗜️ Gzip siblings of large dev-served files: eligibility by kind, size and accepted encodings, one content-keyed sibling per revision made once in the background, and a prewarm over a served tree.
 *
 * @see ../🟦️.ts — `serveFileWithValidatorsV1`, the only reader
 * @see ../../../../🧪️tests/🧩️suite/📦️asset-delivery/🟦️.ts — the delivery contract */
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream, existsSync, mkdirSync, readdirSync, renameSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";

const GZIP_MINIMUM_BYTES = 1024n * 1024n;
const GZIP_KINDS: ReadonlySet<string> = new Set([".wasm", ".js", ".mjs", ".cjs", ".json", ".bin", ".data"]);
const SIBLING_ROOT = join(tmpdir(), "semio-gzip-siblings");
const pending = new Map<string, Promise<string>>();

/** 📏️ Whether a file of this kind and size is answered gzip-encoded to a client sending this `Accept-Encoding`. */
export function gzipEligibleV1(filePath: string, size: bigint, acceptEncoding: string | readonly string[] | undefined): boolean {
  if (size < GZIP_MINIMUM_BYTES || !GZIP_KINDS.has(extname(filePath).toLowerCase())) return false;
  const header = typeof acceptEncoding === "string" ? acceptEncoding : acceptEncoding?.join(",");
  return (header ?? "").split(",").some((entry) => {
    const [name, ...parameters] = entry.trim().toLowerCase().split(";");
    const q = parameters.map((parameter) => parameter.trim()).find((parameter) => parameter.startsWith("q="));
    return (name === "gzip" || name === "*") && (q === undefined || Number(q.slice(2)) > 0);
  });
}

/** 🔑️ The sibling path of one revision (path, size and modification time) of a file. */
function siblingPathOf(filePath: string, size: bigint, mtimeNs: bigint): string {
  return join(SIBLING_ROOT, `${createHash("sha256").update(filePath).digest("hex").slice(0, 32)}-${size.toString(16)}-${mtimeNs.toString(16)}.gz`);
}

/** 🏭️ Makes (once, shared by concurrent callers) and returns the gzip sibling of this revision of the file. */
export function gzipSiblingV1(filePath: string, size: bigint, mtimeNs: bigint): Promise<string> {
  const sibling = siblingPathOf(filePath, size, mtimeNs);
  if (existsSync(sibling)) return Promise.resolve(sibling);
  const running = pending.get(sibling);
  if (running) return running;
  const made = (async () => {
    mkdirSync(SIBLING_ROOT, { recursive: true });
    const partial = `${sibling}.${process.pid}.${Date.now()}.partial`;
    await pipeline(createReadStream(filePath), createGzip({ level: 6 }), createWriteStream(partial));
    renameSync(partial, sibling);
    return sibling;
  })().finally(() => pending.delete(sibling));
  pending.set(sibling, made);
  return made;
}

/** ⏱️ The sibling of this revision if it is ready; otherwise starts making it in the background and answers `undefined`. */
export function gzipSiblingReadyV1(filePath: string, size: bigint, mtimeNs: bigint): string | undefined {
  const sibling = siblingPathOf(filePath, size, mtimeNs);
  if (existsSync(sibling)) return sibling;
  void gzipSiblingV1(filePath, size, mtimeNs).catch(() => undefined);
  return undefined;
}

/** 📦️ The byte size of a ready sibling. */
export function gzipSiblingSizeV1(sibling: string): bigint {
  return statSync(sibling, { bigint: true }).size;
}

/** 🔥️ Makes the siblings of every eligible file below `root` and answers how many eligible files it covered. */
export async function gzipPrewarmV1(root: string, signal?: AbortSignal): Promise<number> {
  let covered = 0;
  for (const entry of readdirSync(root, { recursive: true, withFileTypes: true })) {
    signal?.throwIfAborted();
    if (!entry.isFile()) continue;
    const filePath = join(entry.parentPath, entry.name);
    const stats = statSync(filePath, { bigint: true });
    if (!gzipEligibleV1(filePath, stats.size, "gzip")) continue;
    await gzipSiblingV1(filePath, stats.size, stats.mtimeNs);
    covered += 1;
  }
  return covered;
}