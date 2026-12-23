#!/usr/bin/env repo
/** 🏪 Runtime-installable extension store — unpack `.semio` packages, materialize for native/web, dev-server install + the
 * `extension-modules.watch` stream route. */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, watch, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { tmpdir } from "node:os";
import { DEV_STREAM_ROUTES, decodePackValue, encodePackValue } from "../../../../📦️packages/🟦️typescript/🟦️.ts";
import type { StreamMuxJsonV1, StreamMuxServerV1 } from "@semio-tech/framework/io/stream-mux";
import { decodeOwnedZip, encodeOwnedZip } from "../🟦️.ts";
import { parseInstallationDirectoryV1, installationDirectoryCollision, installationDirectoryEmoji } from "../../../../../../📦️packages/🟦️typescript/🪪️identity/📁️installation/🟦️.ts";
import type { LocalizedLabel } from "@semio-tech/framework-manifest/generated/ui-axes";
import { parseLocalizedLabelV1 } from "@semio-tech/framework-manifest/localized-labels";
import { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, moduleRoutePath } from "../../📇️registry/📦️deployment/🟦️.ts";
import {
  PLUGIN_HOST_SHIM_FILE,
  SHARD_WORKER_FILE,
  type PluginWebMaterializeContext,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import {
  PREVIEW2_VENDOR_RELATIVE,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🕸️imports/🟦️.ts";
import {
  ensurePreview2ShimVendorAt,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import {
  hostShimSource,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import {
  pluginComponentBridgeSource,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import {
  shardWorkerSource,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import {
  transpilePluginComponent,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🟦️.ts";

//#region 🔖️Constants
export const EXTENSION_STATIC_ROUTE = MODULE_EXTENSION_ROUTE;
export const EXTENSION_INSTALL_PATH = `${EXTENSION_STATIC_ROUTE}/install`;
export const EXTENSION_WATCH_MARKER = "👀️extension-watch.json";
export const EXTENSION_INSTALL_META = "📥️install.json";
export const EXTENSION_COMPONENT_FILE = "component.wasm";
/** 📇️ The component's published descriptor, packed and served beside its module: the shell admits a module only by it. */
export const EXTENSION_DESCRIPTOR_FILE = "🔣️.json";
export const EXTENSION_MANIFEST_ZIP_ENTRY = "manifest.semio";
export const EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI = "🛂️manifest.semio";
export const EXTENSION_PACKAGE_FORMAT = 1;
export const EXTENSION_PACKAGE_ENVELOPE_TOKEN = "os.extension.pack v1";

const SEMIO_BINARY_MAGIC = new Uint8Array([0x89, 0x53, 0x45, 0x4d, 0x0d, 0x0a, 0x1a, 0x0a]);
const FOLDER_WATCH_DEBOUNCE_MS = 200;
const EXTENSION_VERSION_PATTERN = /^\d+(\.\d+){0,2}(-[0-9A-Za-z.-]+)?$/u;
const WEBASSEMBLY_MAGIC = [0x00, 0x61, 0x73, 0x6d] as const;
//#endregion 🔖️Constants

//#region 🔖️Types
export type ExtensionManifestRecord = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly label: LocalizedLabel;
  readonly version: string;
  readonly extends: string;
  readonly capabilities?: readonly unknown[];
  readonly contributions?: readonly unknown[];
};

/** 📦 On-disk `.sxt` manifest (`🛂️manifest.semio` inside the zip), camelCase JSON matching `ExtensionPackageManifest`. */
export type ExtensionPackageManifestRecord = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly label: LocalizedLabel;
  readonly version: string;
  readonly extends: string;
  readonly capabilities: readonly string[];
  readonly contributions: unknown;
  readonly packageFormat: number;
};

/** 📇️ The part of a published descriptor the store checks; everything else is served unchanged. */
export type ExtensionDescriptorRecord = { readonly manifest: { readonly pluginId: string; readonly version: string } };

export type InstalledExtensionRecord = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly version: string;
  readonly label: LocalizedLabel;
  readonly extends: string;
  readonly moduleUrl: string;
  readonly packageHash: string;
  readonly installedAt: number;
};

export type ExtensionInstallResult = InstalledExtensionRecord;

export type ExtensionMaterializeInput = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly version: string;
  readonly wasmBytes: Uint8Array;
  readonly assets: ReadonlyMap<string, Uint8Array>;
  readonly outDir: string;
  readonly materializeCtx: PluginWebMaterializeContext;
};

export type ExtensionMaterializer = (input: ExtensionMaterializeInput) => Promise<{ readonly moduleUrl: string }>;

export type ExtensionSourceEvent =
  | { readonly kind: "snapshot"; readonly extensions: readonly InstalledExtensionRecord[] }
  | { readonly kind: "installed"; readonly extensionId: string; readonly version: string; readonly installedAt: number; readonly moduleUrl: string }
  | { readonly kind: "uninstalled"; readonly extensionId: string };

export type ExtensionStore = {
  readonly installRoot: string;
  installFromBytes(bytes: Uint8Array): Promise<ExtensionInstallResult>;
  installFromUrl(url: string): Promise<ExtensionInstallResult>;
  uninstall(extensionId: string): Promise<void>;
  listInstalled(): Promise<readonly InstalledExtensionRecord[]>;
};

type BackboneServerRequest = { readonly url?: string; readonly method?: string; readonly on: (event: string, listener: () => void) => void };
type BackboneServerResponse = {
  statusCode: number;
  setHeader(name: string, value: string): void;
  write(chunk: string): void;
  end(chunk?: string): void;
};
//#endregion 🔖️Types

//#region 🔖️Package
function packageContentHash(bytes: Uint8Array): string {
  return createHash("sha256").update(bytes).digest("hex");
}

function unwrapSemioEnvelope(bytes: Uint8Array): Uint8Array {
  if (bytes.length < 12 || !SEMIO_BINARY_MAGIC.every((value, index) => bytes[index] === value)) {
    return bytes;
  }
  const tokenLen = new DataView(bytes.buffer, bytes.byteOffset + 8, 4).getUint32(0, true);
  const payloadStart = 12 + tokenLen;
  if (payloadStart > bytes.length) throw new Error("truncated semio extension package envelope");
  return bytes.subarray(payloadStart);
}

/** 📨 Wraps deflate zip bytes in the Wave-1.A semio binary envelope (`os.extension.pack v1`). */
export function wrapExtensionPackageEnvelope(zipBytes: Uint8Array): Uint8Array {
  const tokenBytes = new TextEncoder().encode(EXTENSION_PACKAGE_ENVELOPE_TOKEN);
  const out = new Uint8Array(SEMIO_BINARY_MAGIC.length + 4 + tokenBytes.length + zipBytes.length);
  out.set(SEMIO_BINARY_MAGIC, 0);
  new DataView(out.buffer, out.byteOffset + 8, 4).setUint32(0, tokenBytes.length, true);
  out.set(tokenBytes, 12);
  out.set(zipBytes, 12 + tokenBytes.length);
  return out;
}

function buildExtensionZipPayload(manifest: ExtensionPackageManifestRecord, descriptor: ExtensionDescriptorRecord, componentWasm: Uint8Array, assets: ReadonlyMap<string, Uint8Array>): Uint8Array {
  installationDirectoryEmoji(manifest.directoryName);
  if (componentWasm.length === 0) throw new Error("extension component.wasm is empty");
  if (manifest.packageFormat !== EXTENSION_PACKAGE_FORMAT) throw new Error(`invalid extension package format ${manifest.packageFormat}`);
  const manifestBytes = encodePackValue(manifest);
  const files = new Map<string, Uint8Array>([
    [EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI, manifestBytes],
    [EXTENSION_COMPONENT_FILE, componentWasm],
    [EXTENSION_DESCRIPTOR_FILE, new TextEncoder().encode(JSON.stringify(descriptor))],
  ]);
  const assetNames = [...assets.keys()].sort();
  for (const name of assetNames) {
    const payload = assets.get(name);
    if (!payload) continue;
    files.set(name.startsWith("assets/") ? name : `assets/${name}`, payload);
  }
  return encodeOwnedZip(files);
}

/** 📦 Packs manifest + descriptor + wasip2 component bytes into a `.sxt` stream (semio envelope + deterministic deflate zip). */
export function packExtensionPackage(input: { readonly manifest: ExtensionPackageManifestRecord; readonly descriptor: ExtensionDescriptorRecord; readonly componentWasm: Uint8Array; readonly assets?: ReadonlyMap<string, Uint8Array> }): Uint8Array {
  const zipBytes = buildExtensionZipPayload(input.manifest, input.descriptor, input.componentWasm, input.assets ?? new Map());
  return wrapExtensionPackageEnvelope(zipBytes);
}

/** 🔓️ SHA-256 hex digest of the full `.sxt` bytes (matches install-store dedup). */
export function extensionPackageContentHash(bytes: Uint8Array): string {
  return packageContentHash(bytes);
}

function zipEntryBytes(files: ReadonlyMap<string, Uint8Array>, predicate: (name: string) => boolean): Uint8Array | undefined {
  for (const [name, payload] of files) if (predicate(name)) return payload;
  return undefined;
}

function decodeExtensionManifest(manifestBytes: Uint8Array): ExtensionManifestRecord {
  let decoded: unknown;
  try {
    decoded = decodePackValue(manifestBytes);
  } catch {
    decoded = JSON.parse(new TextDecoder().decode(manifestBytes));
  }
  if (!decoded || typeof decoded !== "object") throw new Error("extension manifest is not a pack object");
  const row = decoded as Record<string, unknown>;
  const extensionId = row.extensionId;
  installationDirectoryEmoji(row.directoryName);
  const label = parseLocalizedLabelV1(row.label, "extension manifest label");
  const version = row.version;
  const extendsHost = row.extends;
  if (typeof extensionId !== "string" || !extensionId) throw new Error("extension manifest missing extensionId");
  if (typeof version !== "string" || !version) throw new Error("extension manifest missing version");
  if (!EXTENSION_VERSION_PATTERN.test(version)) throw new Error(`extension manifest version ${JSON.stringify(version)} is not a version number`);
  return {
    extensionId,
    directoryName: row.directoryName as string,
    label,
    version,
    extends: typeof extendsHost === "string" ? extendsHost : "",
    capabilities: Array.isArray(row.capabilities) ? row.capabilities : undefined,
    contributions: Array.isArray(row.contributions) ? row.contributions : undefined,
  };
}

/** 📦 Unpacks a Wave-1.A extension package (semio envelope + deflate zip) into wasm bytes, manifest, and optional assets. */
export function unpackExtensionPackage(bytes: Uint8Array): {
  readonly manifest: ExtensionManifestRecord;
  readonly wasmBytes: Uint8Array;
  readonly descriptorBytes: Uint8Array;
  readonly assets: Map<string, Uint8Array>;
  readonly packageHash: string;
} {
  const packageHash = packageContentHash(bytes);
  const zipBytes = unwrapSemioEnvelope(bytes);
  const files = decodeOwnedZip(zipBytes);
  const manifestBytes =
    zipEntryBytes(files, (name) => name === EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI || name.endsWith(EXTENSION_MANIFEST_ZIP_ENTRY)) ??
    (() => {
      throw new Error(`extension package missing ${EXTENSION_MANIFEST_ZIP_ENTRY}`);
    })();
  const wasmBytes =
    zipEntryBytes(files, (name) => name === EXTENSION_COMPONENT_FILE || name.endsWith(`/${EXTENSION_COMPONENT_FILE}`)) ??
    (() => {
      throw new Error(`extension package missing ${EXTENSION_COMPONENT_FILE}`);
    })();
  if (!WEBASSEMBLY_MAGIC.every((value, index) => wasmBytes[index] === value)) throw new Error(`extension package ${EXTENSION_COMPONENT_FILE} is not a WebAssembly module`);
  const assets = new Map<string, Uint8Array>();
  for (const [name, payload] of files) {
    if (name === EXTENSION_COMPONENT_FILE || name.endsWith(EXTENSION_MANIFEST_ZIP_ENTRY) || name.endsWith(EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI)) continue;
    if (name.startsWith("assets/")) assets.set(name.slice("assets/".length), payload);
  }
  const manifest = decodeExtensionManifest(manifestBytes);
  const descriptorBytes = files.get(EXTENSION_DESCRIPTOR_FILE);
  if (!descriptorBytes) throw new Error(`extension package missing ${EXTENSION_DESCRIPTOR_FILE}`);
  const described = (JSON.parse(new TextDecoder().decode(descriptorBytes)) as Partial<ExtensionDescriptorRecord>).manifest;
  if (described?.pluginId !== manifest.extensionId || described.version !== manifest.version) throw new Error("extension package descriptor names another extension or version than its manifest");
  return { manifest, wasmBytes, descriptorBytes, assets, packageHash };
}
//#endregion 🔖️Package

//#region 🔖️Materializers
/** 🦀 Native host materializer — keeps raw `component.wasm` on disk for wasmtime `Component::from_binary`. */
export const nativeMaterialize: ExtensionMaterializer = async ({ wasmBytes, outDir, directoryName }) => {
  installationDirectoryEmoji(directoryName);
  mkdirSync(outDir, { recursive: true });
  writeFileSync(join(outDir, EXTENSION_COMPONENT_FILE), wasmBytes);
  return { moduleUrl: `${EXTENSION_STATIC_ROUTE}/${directoryName}/${EXTENSION_COMPONENT_FILE}` };
};

/** 🌐 Web materializer — jco transpile + bridge (see `🟦️.ts`). */
export const webMaterialize: ExtensionMaterializer = async ({ wasmBytes, assets, outDir, directoryName, materializeCtx }) => {
  installationDirectoryEmoji(directoryName);
  mkdirSync(outDir, { recursive: true });
  writeFileSync(join(outDir, EXTENSION_COMPONENT_FILE), wasmBytes);
  for (const [rel, payload] of assets) {
    const assetPath = join(outDir, "assets", rel);
    mkdirSync(dirname(assetPath), { recursive: true });
    writeFileSync(assetPath, payload);
  }
  ensurePreview2ShimVendorAt(materializeCtx.preview2VendorDir, materializeCtx.repoRoot);
  const jsBase = EXTENSION_COMPONENT_FILE.replace(/\.wasm$/, "");
  const componentBase = `${jsBase}_component`;
  const artifactDir = mkdtempSync(join(tmpdir(), "semio-ext-jco-"));
  const artifactPath = join(artifactDir, EXTENSION_COMPONENT_FILE);
  try {
    writeFileSync(artifactPath, wasmBytes);
    transpilePluginComponent(artifactPath, outDir, componentBase, materializeCtx);
    writeFileSync(join(outDir, PLUGIN_HOST_SHIM_FILE), hostShimSource());
    writeFileSync(join(outDir, SHARD_WORKER_FILE), shardWorkerSource());
    writeFileSync(join(outDir, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(componentBase));
  } finally {
    rmSync(artifactDir, { recursive: true, force: true });
  }
  return { moduleUrl: `${EXTENSION_STATIC_ROUTE}/${directoryName}/${MODULE_BRIDGE_FILE}` };
};
//#endregion 🔖️Materializers

//#region 🔖️Store
function readInstallMeta(dir: string): InstalledExtensionRecord | undefined {
  const metaPath = join(dir, EXTENSION_INSTALL_META);
  if (!existsSync(metaPath)) return undefined;
  if (lstatSync(dir).isSymbolicLink() || lstatSync(metaPath).isSymbolicLink()) throw new Error("Extension installation metadata must not follow a symlink");
  const meta = JSON.parse(readFileSync(metaPath, "utf8")) as InstalledExtensionRecord;
  installationDirectoryEmoji(meta.directoryName);
  if (meta.directoryName !== basename(dir) || typeof meta.extensionId !== "string" || !meta.extensionId) throw new Error("Extension installation metadata identity mismatch");
  return meta;
}

function scanInstalledExtensions(installRoot: string): InstalledExtensionRecord[] {
  if (!existsSync(installRoot)) return [];
  const rows: InstalledExtensionRecord[] = [];
  for (const entry of readdirSync(installRoot, { withFileTypes: true })) {
    if (!entry.isDirectory() || entry.name.startsWith("_") || entry.name.startsWith(".")) continue;
    const meta = readInstallMeta(join(installRoot, entry.name));
    if (meta) rows.push(meta);
  }
  rows.sort((a, b) => a.extensionId.localeCompare(b.extensionId));
  return rows;
}

function writeWatchMarker(installRoot: string, event: ExtensionSourceEvent): void {
  mkdirSync(installRoot, { recursive: true });
  writeFileSync(join(installRoot, EXTENSION_WATCH_MARKER), `${JSON.stringify({ ...event, emittedAt: Date.now() })}\n`);
}

/** 🏪 Creates an extension store rooted at `installRoot`, using `materializer` for browser or native layouts. */

export function createExtensionStore(options: { readonly installRoot: string; readonly repoRoot: string; readonly materializer: ExtensionMaterializer; readonly mutate?: <T>(work: () => Promise<T>) => Promise<T> }): ExtensionStore {
  const { installRoot, repoRoot, materializer } = options;
  const mutate = <T>(work: () => Promise<T>): Promise<T> => options.mutate ? options.mutate(work) : work();
  const preview2VendorDir = join(installRoot, PREVIEW2_VENDOR_RELATIVE);
  const materializeCtx: PluginWebMaterializeContext = { repoRoot, preview2VendorDir };

  async function materializeInstalled(manifest: ExtensionManifestRecord, wasmBytes: Uint8Array, descriptorBytes: Uint8Array, assets: Map<string, Uint8Array>, packageHash: string): Promise<ExtensionInstallResult> {
    return mutate(async () => {
    installationDirectoryEmoji(manifest.directoryName);
    if (existsSync(installRoot) && lstatSync(installRoot).isSymbolicLink()) throw new Error("Extension install root must not be a symlink");
    const outDir = join(installRoot, manifest.directoryName);
    const existing = existsSync(outDir) ? readInstallMeta(outDir) : undefined;
    if (existsSync(outDir) && existing?.extensionId !== manifest.extensionId) throw new Error("Extension directory is not owned by this public identity");
    const siblings = existsSync(installRoot) ? readdirSync(installRoot).filter((name) => name !== manifest.directoryName) : [];
    if (installationDirectoryCollision(parseInstallationDirectoryV1(manifest.directoryName), siblings)) throw new Error("Extension directory conflicts with a sibling emoji");
    if (scanInstalledExtensions(installRoot).some((entry) => entry.extensionId === manifest.extensionId && entry.directoryName !== manifest.directoryName)) throw new Error("Extension identity already owns a different directory");
    mkdirSync(installRoot, { recursive: true });
    const staging = mkdtempSync(join(installRoot, ".staging-"));
    let moduleUrl: string;
    try {
      ({ moduleUrl } = await materializer({ extensionId: manifest.extensionId, directoryName: manifest.directoryName, version: manifest.version, wasmBytes, assets, outDir: staging, materializeCtx }));
      writeFileSync(join(staging, EXTENSION_DESCRIPTOR_FILE), descriptorBytes);
    } catch (error) {
      rmSync(staging, { recursive: true, force: true });
      throw error;
    }
    const installedAt = Date.now();
    const record: InstalledExtensionRecord = {
      extensionId: manifest.extensionId,
      directoryName: manifest.directoryName,
      version: manifest.version,
      label: manifest.label,
      extends: manifest.extends,
      moduleUrl,
      packageHash,
      installedAt,
    };
    writeFileSync(join(staging, EXTENSION_INSTALL_META), `${JSON.stringify(record, null, 2)}\n`);
    rmSync(outDir, { recursive: true, force: true });
    renameSync(staging, outDir);
    writeWatchMarker(installRoot, { kind: "installed", extensionId: manifest.extensionId, version: manifest.version, installedAt, moduleUrl });
    return record;
    });
  }

  return {
    installRoot,
    async installFromBytes(bytes) {
      const unpacked = unpackExtensionPackage(bytes);
      return materializeInstalled(unpacked.manifest, unpacked.wasmBytes, unpacked.descriptorBytes, unpacked.assets, unpacked.packageHash);
    },
    async installFromUrl(url) {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`extension download failed (${response.status}) for ${url}`);
      const bytes = new Uint8Array(await response.arrayBuffer());
      return this.installFromBytes(bytes);
    },
    async uninstall(extensionId) {
      return mutate(async () => {
      if (existsSync(installRoot) && lstatSync(installRoot).isSymbolicLink()) throw new Error("Extension install root must not be a symlink");
      const installed = scanInstalledExtensions(installRoot).filter((entry) => entry.extensionId === extensionId);
      if (installed.length > 1) throw new Error("Extension identity owns multiple directories");
      if (installed[0]) rmSync(join(installRoot, installed[0].directoryName), { recursive: true, force: true });
      writeWatchMarker(installRoot, { kind: "uninstalled", extensionId });
      });
    },
    async listInstalled() {
      return scanInstalledExtensions(installRoot);
    },
  };
}

/** 🗂️ Default dev install directory beside `🔌️plugin-modules`. */
export function defaultExtensionInstallRoot(repoRoot: string): string {
  return join(repoRoot, "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️extension-modules");
}
//#endregion 🔖️Store

function readRequestBody(req: { on(event: string, listener: (...args: unknown[]) => void): void }): Promise<Buffer> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    req.on("data", (chunk) => chunks.push(Buffer.from(chunk as Uint8Array)));
    req.on("end", () => resolve(Buffer.concat(chunks)));
    req.on("error", (error) => reject(error));
  });
}

//#region 🔌️ExtensionStoreVitePlugin
/** 🔌 Vite middleware: `GET|POST|DELETE /🧩️extension-modules/install` plus the `extension-modules.watch` stream route
 * (snapshot of every installed extension on each fresh open, then `installed`/`uninstalled`) on the serve's stream channel,
 * which the serve owner passes as `streams` (the dev serves pass `devStreamMuxServer` from `🧑‍💻dev/🔌️vite-plugins`).
 * `pre`, like the static mount of the same `/🧩️extension-modules` route: the mount answers 404 for every path its install
 * root lacks, so an unmarked store would never see its own install endpoint (ticket 26/09/23 U5). The dev serve lists the
 * store before its static mounts; law: "extension store route precedence" in `../🧪️tests/🧪️authored-extension-installation-identity`. */
export function semioExtensionStoreVitePlugin<HttpServer>(options: { readonly installRoot: string; readonly repoRoot: string; readonly materializer?: ExtensionMaterializer; readonly mutate?: <T>(work: () => Promise<T>) => Promise<T>; readonly streams: (httpServer: HttpServer | null | undefined) => StreamMuxServerV1 }) {
  const store = createExtensionStore({
    installRoot: options.installRoot,
    repoRoot: options.repoRoot,
    materializer: options.materializer ?? webMaterialize,
    mutate: options.mutate,
  });
  return {
    name: "semio-extension-store",
    enforce: "pre" as const,
    configureServer(server: { middlewares: { use: (handler: (req: BackboneServerRequest, res: BackboneServerResponse, next: () => void) => void) => void }; httpServer?: HttpServer | null }) {
      const mux = options.streams(server.httpServer);
      mux.route(DEV_STREAM_ROUTES.extensionModules, {
        admit: (key) => key === "",
        snapshot: async () => ({ kind: "snapshot", extensions: (await store.listInstalled()) as unknown as StreamMuxJsonV1 }),
      });
      mkdirSync(store.installRoot, { recursive: true });
      const markerPath = join(store.installRoot, EXTENSION_WATCH_MARKER);
      let debounceTimer: ReturnType<typeof setTimeout> | undefined;
      watch(store.installRoot, (_eventType, filename) => {
        if (filename !== EXTENSION_WATCH_MARKER) return;
        if (debounceTimer) clearTimeout(debounceTimer);
        debounceTimer = setTimeout(() => {
          if (!existsSync(markerPath)) return;
          let marker: ExtensionSourceEvent & { emittedAt?: number };
          try {
            marker = JSON.parse(readFileSync(markerPath, "utf8")) as ExtensionSourceEvent & { emittedAt?: number };
          } catch {
            return;
          }
          const { emittedAt: _ignored, ...event } = marker;
          mux.publish(DEV_STREAM_ROUTES.extensionModules, "", event as unknown as StreamMuxJsonV1);
        }, FOLDER_WATCH_DEBOUNCE_MS);
      });
      server.middlewares.use(async (req, res, next) => {
        const requestPath = moduleRoutePath(req.url ?? "");
        if (requestPath !== EXTENSION_INSTALL_PATH) return next();
        try {
          if (req.method === "GET") {
            res.statusCode = 200;
            res.setHeader("content-type", "application/json");
            res.end(JSON.stringify(await store.listInstalled()));
            return;
          }
          if (req.method === "DELETE") {
            const extensionId = new URL(req.url ?? "", "http://localhost").searchParams.get("extensionId");
            if (!extensionId) throw new Error("extensionId query parameter is required");
            await store.uninstall(extensionId);
            res.statusCode = 200;
            res.setHeader("content-type", "application/json");
            res.end(JSON.stringify({ extensionId }));
            return;
          }
          if (req.method !== "POST") return next();
          const contentType = (req as { headers?: Record<string, string> }).headers?.["content-type"] ?? "";
          let result: ExtensionInstallResult;
          if (contentType.includes("application/json")) {
            const body = JSON.parse((await readRequestBody(req)).toString("utf8")) as { url?: string };
            if (!body.url) throw new Error("JSON body must include { url }");
            result = await store.installFromUrl(body.url);
          } else {
            const bytes = await readRequestBody(req);
            if (bytes.length === 0) throw new Error("empty extension package body");
            result = await store.installFromBytes(new Uint8Array(bytes));
          }
          res.statusCode = 200;
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify(result));
        } catch (error) {
          res.statusCode = 400;
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify({ error: error instanceof Error ? error.message : String(error) }));
        }
      });
    },
  };
}
//#endregion 🔌️ExtensionStoreVitePlugin

