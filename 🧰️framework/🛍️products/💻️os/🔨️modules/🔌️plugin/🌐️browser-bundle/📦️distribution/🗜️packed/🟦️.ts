/** 🗜️ Packs the large component cores of a finished static site into hashed gzip parts a static host accepts.
 * @see ./🧬️schema/🔣️.json
 * @see ./📥️loader/🟦️.ts */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import type { PackedFileV1, PackedPartV1 } from "./📥️loader/🟦️.ts";

export const PACKED_SITE_POLICY_V1 = schema.$defs.PackedSitePolicyV1.const;
/** 📜️ Serializes the declared packed files using the canonical site manifest schema. */
export function packedSiteManifestTextV1(files: readonly PackedFileV1[]): string {
  return JSON.stringify({ schema: PACKED_SITE_POLICY_V1.manifestSchema, files }, null, 1) + "\n";
}

const coreName = /\.core\d*\.wasm$/u;

export type PackedSiteFile = { readonly path: string; readonly bytes: number };
export type PackStaticSiteOptions = {
  readonly signal?: AbortSignal;
  readonly progress?: (step: { readonly file: string; readonly doneBytes: number; readonly totalBytes: number }) => void;
  readonly level?: number;
  readonly partBytes?: number;
  readonly minimumPackedBytes?: number;
  readonly hostFileBytes?: number;
  readonly hostSiteBytes?: number;
};

/** 📇️ Lists every regular file below `root` as `/`-separated relative paths in stable order; links are refused. */
async function siteFiles(root: string, prefix = ""): Promise<PackedSiteFile[]> {
  const files: PackedSiteFile[] = [];
  for (const name of (await readdir(join(root, prefix))).sort()) {
    const path = prefix ? prefix + "/" + name : name, stat = await lstat(join(root, path));
    if (stat.isDirectory()) files.push(...await siteFiles(root, path));
    else if (stat.isFile()) files.push({ path, bytes: stat.size });
    else throw new Error("packed-site.not-a-file: " + path);
  }
  return files;
}

/** ✂️ Streams one file through gzip into numbered parts, hashing the original and every part on the way. */
async function packFile(root: string, file: PackedSiteFile, partBytes: number, written: string[], options: PackStaticSiteOptions): Promise<PackedFileV1> {
  const whole = createHash("sha256"), parts: PackedPartV1[] = [], pending: Buffer[] = [];
  let held = 0, done = 0;
  const flush = async (bytes: number) => {
    const joined = Buffer.concat(pending), part = joined.subarray(0, bytes), path = `${file.path}.gz.${String(parts.length).padStart(3, "0")}`;
    pending.length = 0;
    if (joined.length > bytes) pending.push(joined.subarray(bytes));
    held = joined.length - bytes;
    await writeFile(join(root, path), part, { flag: "wx", signal: options.signal });
    written.push(path);
    parts.push({ path, bytes: part.length, sha256: createHash("sha256").update(part).digest("hex") });
  };
  const measure = new Transform({ transform(chunk: Buffer, _encoding, next) {
    whole.update(chunk);
    done += chunk.length;
    options.progress?.({ file: file.path, doneBytes: done, totalBytes: file.bytes });
    next(null, chunk);
  } });
  const split = new Writable({
    write(chunk: Buffer, _encoding, next) {
      pending.push(chunk);
      held += chunk.length;
      (async () => { while (held >= partBytes) await flush(partBytes); })().then(() => next(), next);
    },
    final(next) { (held ? flush(held) : Promise.resolve()).then(() => next(), next); },
  });
  await pipeline(createReadStream(join(root, file.path)), measure, createGzip({ level: options.level ?? 9 }), split, { signal: options.signal });
  return { path: file.path, bytes: file.bytes, sha256: whole.digest("hex"), encoding: "gzip", encodedBytes: parts.reduce((total, part) => total + part.bytes, 0), parts };
}

/** 📦️ Replaces every large component core below `outputRoot` with gzip parts, writes the packed manifest and returns every file of the finished site; refuses files or a site above the host limits. An already packed site is answered unchanged. */
export async function packStaticSite(outputRoot: string, options: PackStaticSiteOptions = {}): Promise<PackedSiteFile[]> {
  const { manifestFile } = PACKED_SITE_POLICY_V1;
  const partBytes = options.partBytes ?? PACKED_SITE_POLICY_V1.partBytes, minimum = options.minimumPackedBytes ?? PACKED_SITE_POLICY_V1.minimumPackedBytes;
  const hostFileBytes = options.hostFileBytes ?? PACKED_SITE_POLICY_V1.hostFileBytes, hostSiteBytes = options.hostSiteBytes ?? PACKED_SITE_POLICY_V1.hostSiteBytes;
  if (!Number.isSafeInteger(partBytes) || partBytes < 1 || partBytes > hostFileBytes) throw new Error("packed-site.part-bytes-invalid: " + partBytes);
  options.signal?.throwIfAborted();
  const before = await siteFiles(outputRoot);
  const large = before.filter((file) => coreName.test(file.path) && file.bytes >= minimum);
  if (before.some((file) => file.path === manifestFile)) {
    if (large.length === 0) return before;
    throw new Error("packed-site.stale-manifest: " + large.map((file) => file.path).join(", "));
  }
  const oversized = before.find((file) => file.bytes > hostFileBytes && !large.includes(file));
  if (oversized) throw new Error(`packed-site.file-over-host-limit: ${oversized.path} (${oversized.bytes} > ${hostFileBytes})`);
  const written: string[] = [], files: PackedFileV1[] = [];
  try {
    for (const file of large) files.push(await packFile(outputRoot, file, partBytes, written, options));
    await writeFile(join(outputRoot, manifestFile), packedSiteManifestTextV1(files), { flag: "wx", signal: options.signal });
    written.push(manifestFile);
  } catch (error) {
    for (const path of written) await rm(join(outputRoot, path), { force: true });
    throw error;
  }
  for (const file of large) await rm(join(outputRoot, file.path));
  const after = await siteFiles(outputRoot), total = after.reduce((sum, file) => sum + file.bytes, 0);
  if (total > hostSiteBytes) throw new Error(`packed-site.site-over-host-limit: ${total} > ${hostSiteBytes}`);
  return after;
}
