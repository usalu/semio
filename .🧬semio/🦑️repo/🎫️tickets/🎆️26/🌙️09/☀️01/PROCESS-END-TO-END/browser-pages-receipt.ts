import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile } from "node:fs/promises";
import { join, relative, resolve, sep } from "node:path";
import { Readable, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { admitTranspileReceiptV1, selectedTranspileCoresV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";

type VerificationOptions = Readonly<{ signal?: AbortSignal; progress?: (row: Readonly<{ component?: string; core: string; bytes: number; total: number }>) => void }>;

type File = Readonly<{ path: string; bytes: number; sha256: string }>;
type Part = Readonly<{ file: string; bytes: number }>;

type StaticPart = Readonly<{ path: string; bytes: number }>;
type StaticCore = Readonly<{ path: string; encoding?: "identity"; bytes: number; sha256: string; parts: readonly StaticPart[] }>;
type StaticSite = Readonly<{ root: string; release?: string; files: readonly StaticCore[] }>;

const optionalLstat = (path: string) => lstat(path).catch((error: NodeJS.ErrnoException) => {
  if (error.code !== "ENOENT") throw error;
  return undefined;
});
const gzipCoreName = (core: File) => core.path.replace(/\.wasm$/u, "-"+core.sha256.slice(0, 16)+".wasm.gz.bin");

async function* staticCoreParts(site: StaticSite, entry: StaticCore, core: File, signal?: AbortSignal): AsyncGenerator<Uint8Array> {
  const partPattern = /^\/(?:r\/([a-f0-9]{12})\/)?semio-parts\/([a-f0-9]{64})\.gzpart$/u;
  if (!Array.isArray(entry.parts) || !entry.parts.length || (entry.encoding !== undefined && entry.encoding !== "identity") ||
      !Number.isSafeInteger(entry.bytes) || entry.bytes <= 0 || !/^[a-f0-9]{64}$/.test(entry.sha256) ||
      (entry.encoding === undefined && (entry.bytes !== core.bytes || entry.sha256 !== core.sha256))) {
    throw Error("Invalid static core receipt "+core.path);
  }
  const whole = createHash("sha256");
  let bytes = 0;
  for (const part of entry.parts) {
    signal?.throwIfAborted();
    const match = typeof part?.path === "string" ? partPattern.exec(part.path) : null;
    if (!match || (match[1] !== undefined && match[1] !== site.release) ||
        !Number.isSafeInteger(part.bytes) || part.bytes <= 0 || part.bytes > 20*1024*1024) throw Error("Invalid static core part");
    const file = join(site.root, part.path.slice(1));
    const stat = await lstat(file);
    if (!stat.isFile() || stat.size !== part.bytes) throw Error("Static part length differs for "+part.path);
    const digest = createHash("sha256");
    for await (const chunk of createReadStream(file, { signal })) {
      digest.update(chunk);
      whole.update(chunk);
      bytes += chunk.length;
      yield chunk;
    }
    if (digest.digest("hex") !== match[2]) throw Error("Static part digest differs for "+part.path);
  }
  if (entry.encoding === "identity" && (bytes !== entry.bytes || whole.digest("hex") !== entry.sha256)) {
    throw Error("Encoded static core differs for "+core.path);
  }
}

async function* compressedCore(directory: string, core: File, site?: StaticSite, signal?: AbortSignal): AsyncGenerator<Uint8Array> {
  signal?.throwIfAborted();
  const packed = await readFile(join(directory, core.path+".pack.json"), { encoding: "utf8", signal }).catch((error: NodeJS.ErrnoException) => {
    if (error.code !== "ENOENT") throw error;
    return undefined;
  });
  if (packed === undefined) {
    const names = [gzipCoreName(core), core.path+".gz.bin"];
    if (site) {
      const component = relative(site.root, directory).split(sep).map(encodeURIComponent).join("/");
      const paths = new Set([...names, core.path].map(name => "/"+component+"/"+name));
      const rows = site.files.filter(row => paths.has(row.path));
      if (rows.length > 1) throw Error("Ambiguous static core "+core.path);
      if (rows[0]) {
        yield* staticCoreParts(site, rows[0], core, signal);
        return;
      }
    }
    for (const name of names) {
      signal?.throwIfAborted();
      const direct = join(directory, name);
      const file = await optionalLstat(direct);
      if (!file) continue;
      if (!file.isFile()) throw Error("Invalid compressed core "+core.path);
      yield* createReadStream(direct, { signal });
      return;
    }
    throw Error("Missing compressed core "+core.path);
  }
  const manifest = JSON.parse(packed);
  if (manifest.version !== 1 || manifest.encoding !== "gzip" || !Array.isArray(manifest.parts) || !manifest.parts.length) {
    throw Error("Invalid pack manifest for "+core.path);
  }
  for (const part of manifest.parts as Part[]) {
    signal?.throwIfAborted();
    if (!part || !/^[a-f0-9]{32}\.bin$/.test(part.file) || !Number.isSafeInteger(part.bytes) || part.bytes <= 0 ||
        part.bytes > 16 * 1024 * 1024) throw Error("Invalid pack part for "+core.path);
    const path = join(directory, part.file);
    const file = await lstat(path);
    if (!file.isFile() || file.size !== part.bytes) throw Error("Pack part bytes differ for "+part.file);
    yield* createReadStream(path, { signal });
  }
}

export async function verifyPackedPagesCore(directory: string, core: File, site?: StaticSite, options: VerificationOptions = {}): Promise<void> {
  options.signal?.throwIfAborted();
  if (!/^[\w.-]+\.core\d*\.wasm$/.test(core.path)) throw Error("Invalid core filename "+core.path);
  const hash = createHash("sha256");
  let bytes = 0;
  await pipeline(Readable.from(compressedCore(directory, core, site, options.signal)), createGunzip(), new Writable({
    write(chunk: Buffer, _encoding, done) {
      bytes += chunk.length;
      if (bytes > core.bytes) return done(Error("Core bytes exceed receipt for "+core.path));
      hash.update(chunk);
      options.progress?.({ core: core.path, bytes, total: core.bytes });
      done();
    },
  }), { signal: options.signal });
  options.signal?.throwIfAborted();
  if (bytes !== core.bytes || hash.digest("hex") !== core.sha256) throw Error("Core bytes or digest differ for "+core.path);
}

export async function verifyPagesComponent(owner: string, published: string, id: string, site?: StaticSite, options: VerificationOptions = {}): Promise<number> {
  options.signal?.throwIfAborted();
  const receiptName = "🧾️receipt.json";
  const bytes = await readFile(join(owner, receiptName), { signal: options.signal });
  const receipt = parseComponentReceiptV1(bytes.toString("utf8"));
  if (receipt.pluginId !== id || receipt.packageId !== "semio:"+id || receipt.profile !== "release") {
    throw Error("Invalid Release identity for "+id);
  }
  const manifest = admitTranspileReceiptV1(JSON.parse(await readFile(join(owner, "🧾️transpile.json"), { encoding: "utf8", signal: options.signal })));
  if (manifest.profile !== "release" || manifest.rawComponentSha256 !== receipt.wasmSha256 ||
      manifest.componentReceiptSha256 !== createHash("sha256").update(bytes).digest("hex")) {
    throw Error("Invalid Release transpile binding for "+id);
  }
  if (!bytes.equals(await readFile(join(published, receiptName), { signal: options.signal }))) throw Error("Published receipt differs for "+id);
  const selected = selectedTranspileCoresV1(manifest);
  for (const core of selected) {
    options.signal?.throwIfAborted();
    await verifyPackedPagesCore(published, core, site, { ...options, progress: options.progress && (row => options.progress!({ ...row, component: id })) });
  }
  return selected.length;
}

/** 🧾️ Compares the five published component byte streams with the selected cores in their Release receipts. */
export async function verifyPagesPublication(cut: string, site: string, options: VerificationOptions = {}): Promise<void> {
  options.signal?.throwIfAborted();
  const targets = [
    ["process", "🏭️process", "🔌️plugin-modules"],
    ["process-extension-concrete", "🏙️process-extension-concrete", "🧩️extension-modules"],
    ["process-extension-metal", "🔩️process-extension-metal", "🧩️extension-modules"],
    ["process-extension-robotic", "🤖️process-extension-robotic", "🧩️extension-modules"],
    ["process-extension-wood", "🪓️process-extension-wood", "🧩️extension-modules"],
  ] as const;
  const root = resolve(site), manifestPath = join(root, "semio-site.json");
  const manifest = await optionalLstat(manifestPath) ? JSON.parse(await readFile(manifestPath, { encoding: "utf8", signal: options.signal })) : undefined;
  if (manifest && (manifest.version !== 1 || !Array.isArray(manifest.files) ||
      (manifest.release !== undefined && !/^[a-f0-9]{12}$/.test(manifest.release)))) throw Error("Invalid static site manifest");
  for (const [id, directory, route] of targets) {
    options.signal?.throwIfAborted();
    const stable = join(root, route, directory);
    const released = manifest?.release && join(root, "r", manifest.release, route, directory);
    const published = released && await optionalLstat(join(released, "🧾️receipt.json")) ? released : stable;
    const count = await verifyPagesComponent(resolve(cut, "browser", "release", "modules", directory), published, id,
      manifest && { root, release: manifest.release, files: manifest.files }, options);
    console.log(id+": Release receipt and "+count+" packed Wasm cores verified");
  }
}

if (import.meta.main) {
  const [cut, site, ...extra] = process.argv.slice(2);
  if (!cut || !site || extra.length) throw Error("Pass the receipted Release products root and staged Pages root");
  await verifyPagesPublication(cut, site);
}
