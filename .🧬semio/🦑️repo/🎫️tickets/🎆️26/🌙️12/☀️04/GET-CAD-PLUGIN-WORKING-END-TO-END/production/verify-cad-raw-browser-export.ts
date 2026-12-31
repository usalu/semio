import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, readdir, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { validateJsonSchemaSubset } from "../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { COMPONENT_RECEIPT_FILE } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";
import { COMPONENT_SOURCES_FILE } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { verifyOrdinaryBrowserBindingV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import { admitTranspileReceiptV1, selectedTranspileCoresV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";
import { jsonDocumentDuplicateKeys } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧬️schema/🔣️json-document/🟦️.ts";
import { viteStorageLayoutV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/💾️storage/🟦️.ts";
import { repositoryCachePartitionRootV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import rawSchema from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧬️raw/🔣️.json" with { type: "json" };
import components from "./cad-release-components.json" with { type: "json" };

const owner = "os-dev:local-site:cad:react";
const limit = 16 * 1024 * 1024;
const maximumFiles = 65536;
const maximumBytes = 8 * 1024 ** 3;
const suffix = ".gz.bin";
const wasm = Buffer.of(0, 97, 115, 109, 1, 0, 0, 0);
const text = new TextDecoder("utf-8", { fatal: true });
const compare = (a: string, b: string) => Buffer.from(a).compare(Buffer.from(b));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
type Facts = Awaited<ReturnType<typeof stat>>;
type File = Readonly<{ path: string; size: number; sha256: string }>;
type Receipt = Readonly<{ schema: string; product: string; owner: string; source: string; output: string; files: readonly File[] }>;
type Core = Readonly<{ path: string; bytes: number; sha256: string }>;
type Evidence = Readonly<{ receipt: Uint8Array; sources: Uint8Array; descriptor: Uint8Array; pack: Uint8Array }>;
export type CadRawBrowserModelV1 = Readonly<{ componentId: string; sha256: string; evidence?: Evidence; recheckHead?: () => void }>;

const stat = (path: string) => lstat(path, { bigint: true });
const identity = (facts: Facts) => [facts.dev, facts.ino, facts.mode, facts.nlink, facts.size, facts.mtimeNs, facts.ctimeNs].join(":");
const inside = (parent: string, child: string) => {
  const name = relative(parent, child);
  return !!name && !isAbsolute(name) && name !== ".." && !name.startsWith(".." + sep);
};
const portable = (name: string) => name.length <= 256 && name === name.normalize("NFC") && !/[\\:\u0000-\u001f]/u.test(name)
  && !isAbsolute(name) && name.split("/").every(part => !!part && part !== "." && part !== "..");

function json(bytes: Uint8Array): unknown {
  const source = text.decode(bytes);
  if (jsonDocumentDuplicateKeys(source).length) throw Error("Duplicate raw export JSON field");
  return JSON.parse(source);
}

async function withFile<T>(path: string, max: number, signal: AbortSignal, read: (file: Awaited<ReturnType<typeof open>>, size: number) => Promise<T>): Promise<T> {
  signal.throwIfAborted();
  const before = await stat(path);
  if (!before.isFile() || before.nlink !== 1n || before.size > BigInt(max)) throw Error("Invalid raw export file: " + path);
  const handle = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    if (identity(await handle.stat({ bigint: true })) !== identity(before)) throw Error("Raw export file changed: " + path);
    const value = await read(handle, Number(before.size));
    if (identity(await handle.stat({ bigint: true })) !== identity(before) || identity(await stat(path)) !== identity(before)) {
      throw Error("Raw export file changed: " + path);
    }
    signal.throwIfAborted();
    return value;
  } finally { await handle.close(); }
}

function inspectReceipt(value: unknown, source: string, output: string): Receipt {
  if (validateJsonSchemaSubset(rawSchema, value).length) throw Error("Invalid raw browser export receipt");
  const receipt = value as Receipt;
  if (receipt.product !== "cad" || receipt.owner !== owner || receipt.source !== source || receipt.output !== output ||
      receipt.files.length > maximumFiles || receipt.files.reduce((sum, row) => sum + row.size, 0) > maximumBytes ||
      receipt.files.some((row, i) => !portable(row.path) || !Number.isSafeInteger(row.size) ||
        join(output, row.path).length > 256 || i > 0 && compare(receipt.files[i - 1]!.path, row.path) >= 0)) {
    throw Error("Wrong CAD raw export owner, route or inventory");
  }
  return receipt;
}

async function verifyFile(root: string, row: File, signal: AbortSignal): Promise<void> {
  await withFile(join(root, row.path), row.size, signal, async (file, size) => {
    const hash = createHash("sha256");
    for await (const chunk of file.createReadStream({ autoClose: false, signal })) hash.update(chunk);
    if (size !== row.size || hash.digest("hex") !== row.sha256) throw Error("Raw export byte identity differs: " + row.path);
  });
}

async function observeCore(path: string, encoded: File, expected: Core, signal: AbortSignal): Promise<Core> {
  const rawHash = createHash("sha256");
  let rawBytes = 0;
  let header = Buffer.alloc(0);
  await withFile(path, encoded.size, signal, async (file, size) => {
    if (size !== encoded.size) throw Error("Wrong encoded core extent");
    const compressedHash = createHash("sha256");
    const source = file.createReadStream({ autoClose: false, signal });
    source.on("data", chunk => compressedHash.update(chunk));
    await pipeline(source, createGunzip(), new Writable({
      write(chunk: Buffer, _encoding, done) {
        rawBytes += chunk.length;
        if (rawBytes > expected.bytes) return done(Error("Decoded core exceeds its transpile extent"));
        rawHash.update(chunk);
        if (header.length < 8) header = Buffer.concat([header, chunk.subarray(0, 8 - header.length)]);
        done();
      },
    }), { signal });
    if (compressedHash.digest("hex") !== encoded.sha256) throw Error("Encoded core differs from raw export receipt");
  });
  const sha256 = rawHash.digest("hex");
  if (!header.equals(wasm) || rawBytes !== expected.bytes || sha256 !== expected.sha256) throw Error("Decoded core differs from transpile evidence");
  return { path: expected.path, bytes: rawBytes, sha256 };
}

/** 🔐 Reads the private copy of one registered CAD release output without reopening Products. */
export async function openCadRawBrowserExportV1(workspace: string, exportRoot: string, signal = new AbortController().signal) {
  workspace = await realpath(workspace);
  const root = resolve(exportRoot);
  if (!inside(workspace, root) || await realpath(root) !== root) throw Error("Physical in-workspace CAD raw export required");
  const supplied = viteStorageLayoutV1(repositoryCachePartitionRootV1(workspace, "products"), "release", owner).output;
  const receiptPath = root + ".json";
  const readReceipt = () => withFile(receiptPath, limit, signal, file => file.readFile());
  const receiptBytes = await readReceipt();
  const exportReceipt = inspectReceipt(json(receiptBytes), supplied, root);
  const files = new Map(exportReceipt.files.map(row => [row.path, row]));
  if (!files.has("index.html") || files.has(".static-site.json") || files.has("semio-site.json")) {
    throw Error("Raw Vite distribution required");
  }
  const known = new Map<string, string>();

  const inventory = async (directory: string, name: string, initialize: boolean) => {
    signal.throwIfAborted();
    const before = await stat(directory);
    if (!before.isDirectory()) throw Error("Invalid raw export directory: " + directory);
    const key = identity(before);
    if (initialize) known.set(name, key);
    else if (known.get(name) !== key) throw Error("Raw export inventory changed");
    for (const leaf of await readdir(directory, { withFileTypes: true })) {
      const current = name ? name + "/" + leaf.name : leaf.name;
      const path = join(directory, leaf.name);
      if (!portable(current) || join(root, current).length > 256) throw Error("Invalid raw export route");
      if (leaf.isDirectory()) await inventory(path, current, initialize);
      else {
        const row = files.get(current);
        if (!leaf.isFile() || !row) throw Error("Unexpected raw export entry: " + current);
        const facts = identity(await stat(path));
        if (initialize) {
          await verifyFile(root, row, signal);
          if (identity(await stat(path)) !== facts) throw Error("Raw export file changed: " + current);
          known.set(current, facts);
        } else if (known.get(current) !== facts) throw Error("Raw export file changed: " + current);
      }
    }
    if (identity(await stat(directory)) !== key) throw Error("Raw export directory changed: " + directory);
  };
  await inventory(root, "", true);
  if ([...files.keys()].some(path => !known.has(path))) throw Error("Missing raw export file");
  const recheck = async () => {
    await inventory(root, "", false);
    if (!(await readReceipt()).equals(receiptBytes)) throw Error("Raw export receipt changed");
  };

  const readComponent = async (model: CadRawBrowserModelV1): Promise<readonly Core[]> => {
    const id = model.componentId as keyof typeof components;
    if (!Object.hasOwn(components, id) || !model.evidence || !/^[0-9a-f]{64}$/u.test(model.sha256)) {
      throw Error("Verified exact native model evidence required");
    }
    model.recheckHead?.();
    const component = components[id];
    const directory = ("extends" in component ? "🧩️extension-modules/" : "🔌️plugin-modules/") + component.directory;
    const base = component.package.replaceAll("-", "_");
    const moduleRoot = join(root, directory);
    const read = async (name: string): Promise<Buffer> => {
      const row = files.get(directory + "/" + name);
      if (!row) throw Error("Missing raw export component evidence: " + name);
      const bytes = await withFile(join(moduleRoot, name), Math.min(limit, row.size), signal, file => file.readFile());
      if (bytes.length !== row.size || sha(bytes) !== row.sha256) throw Error("Raw export component evidence differs: " + name);
      return bytes;
    };
    const [receipt, sources, descriptor, pack, proof, binding] = await Promise.all(
      [COMPONENT_RECEIPT_FILE, COMPONENT_SOURCES_FILE, "🔣️.json", "🛂️.descriptor.semio", "🧾️transpile.json", base + ".js"].map(read),
    );
    if (!files.has(directory + "/🌉️bridge.js")) throw Error("Missing raw export bridge");
    const transpile = admitTranspileReceiptV1(json(proof!));
    const selected = [...selectedTranspileCoresV1(transpile)].sort((a, b) => compare(a.path, b.path));
    const pattern = new RegExp("^" + base + "\\.core[0-9]*\\.wasm(?:\\.gz\\.bin)?$", "u");
    const owned = exportReceipt.files.filter(row => pattern.test(row.path.split("/").at(-1)!));
    const expected = new Set(selected.map(row => row.path + suffix));
    if (!expected.has(base + ".core.wasm" + suffix) || selected.some(row => !pattern.test(row.path) || row.path.endsWith(suffix)) ||
        owned.length !== expected.size || owned.some(row => !row.path.startsWith(directory + "/") || !expected.has(row.path.slice(directory.length + 1)))) {
      throw Error("Wrong CAD raw export component core routes");
    }
    const requested = new Set([...text.decode(binding!).matchAll(/getCoreModule\((['"])([^'"]+\.core[0-9]*\.wasm(?:\.gz\.bin)?)\1\)/gu)].map(match => match[2]!));
    if (requested.size !== expected.size || [...requested].some(path => !expected.has(path))) {
      throw Error("Raw export factory requests differ from its encoded core routes");
    }
    const cores: Core[] = [];
    for (const item of selected) {
      const encoded = files.get(directory + "/" + item.path + suffix)!;
      cores.push(await observeCore(join(root, encoded.path), encoded, item, signal));
    }
    verifyOrdinaryBrowserBindingV1({ ...model.evidence, pluginId: id, rawComponentSha256: model.sha256, base },
      { root: moduleRoot, receipt: receipt!, sources: sources!, descriptor: descriptor!, pack: pack! }, transpile, cores);
    model.recheckHead?.();
    return cores;
  };
  return { readComponent, recheck, receiptSha256: sha(receiptBytes) };
}
