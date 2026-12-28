#!/usr/bin/env repo
/** 🏪 Runtime-installable extension store — unpack `.semio` packages, materialize for native/web, dev-server install + the
 * `extension-modules.watch` stream route. */
import { createHash, randomBytes } from "node:crypto";
import { closeSync, existsSync, fsyncSync, lstatSync, openSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, watch, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { DEV_STREAM_ROUTES, decodePackValue, encodePackValue } from "../../../../📦️packages/🟦️typescript/🟦️.ts";
import { packValueToExactJson } from "../../../../../../🔨️modules/🎁️packs/🟦️.ts";
import { acquireResourceLease } from "@semio-tech/process/leases";
import type { StreamMuxJsonV1, StreamMuxServerV1 } from "@semio-tech/framework/io/stream-mux";
import { decodeOwnedZip, encodeOwnedZip, MAX_ZIP_BYTES } from "../🟦️.ts";
import { parseInstallationDirectoryV1, installationDirectoryCollision, installationDirectoryEmoji } from "../../../../../../📦️packages/🟦️typescript/🪪️identity/📁️installation/🟦️.ts";
import type { LocalizedLabel } from "@semio-tech/framework-manifest/generated/ui-axes";
import { parseLocalizedLabelV1 } from "@semio-tech/framework-manifest/localized-labels";
import { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, moduleRoutePath } from "../../📇️registry/📦️deployment/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, parseComponentReceiptV1 } from "../../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import groupSchema from "./🧬️schema/🧲️groups/🔣️.json" with { type: "json" };
import rosterSchema from "./🧬️schema/📇️roster/🔣️.json" with { type: "json" };
import { extensionPackageDependencies, installedExtensionMetadata } from "./🏷️metadata/🟦️.ts";
export { extensionPackageDependencies } from "./🏷️metadata/🟦️.ts";
import extensionPackageManifestSchema from "../📦️packaging/🧬️schema/🏷️manifest/🔣️.json" with { type: "json" };
import {
  PLUGIN_HOST_SHIM_FILE,
  SHARD_WORKER_FILE,
  type PluginWebMaterializeContext,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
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
  transpilePluginComponentAsync,
} from "../../📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🟦️.ts";

//#region 🔖️Constants
export const EXTENSION_STATIC_ROUTE = MODULE_EXTENSION_ROUTE;
export const EXTENSION_INSTALL_PATH = `${EXTENSION_STATIC_ROUTE}/install`;
export const EXTENSION_WATCH_MARKER = "👀️extension-watch.json";
export const EXTENSION_ROSTER_FILE = ".roster.json";
export const EXTENSION_INSTALL_META = "📥️install.json";
export const EXTENSION_PACKAGE_DIRECTORY = "📦️packages";
const EXTENSION_PACKAGE_ROUTE = `${EXTENSION_STATIC_ROUTE}/${EXTENSION_PACKAGE_DIRECTORY}`;
const EXTENSION_OWNER_FILE = "📛️owner.json";
const PACKAGE_HASH_PATTERN = /^[0-9a-f]{64}$/u;
export const EXTENSION_COMPONENT_FILE = "component.wasm";
/** 📇️ The component's published descriptor, packed and served beside its module: the shell admits a module only by it. */
export const EXTENSION_DESCRIPTOR_FILE = "🔣️.json";
const EXTENSION_DESCRIPTOR_PACK = "🛂️.descriptor.semio";
export const EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI = "🛂️manifest.semio";
export const EXTENSION_PACKAGE_FORMAT = extensionPackageManifestSchema.properties.packageFormat.const;
export const EXTENSION_PACKAGE_ENVELOPE_TOKEN = "os.extension.pack v1";
const MAX_EXTENSION_PACKAGE_BYTES = MAX_ZIP_BYTES + 12 + new TextEncoder().encode(EXTENSION_PACKAGE_ENVELOPE_TOKEN).length;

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
  readonly dependencies: readonly ExtensionPackageDependency[];
  readonly capabilities: readonly string[];
  readonly topicContributions: unknown;
  readonly contributions: unknown;
};

export type ExtensionPackageDependency = { readonly pluginId: string; readonly version: string };

/** 📦 On-disk `.sxt` manifest (`🛂️manifest.semio` inside the zip), camelCase JSON matching `ExtensionPackageManifest`. */
export type ExtensionPackageManifestRecord = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly label: LocalizedLabel;
  readonly version: string;
  readonly extends: string;
  readonly capabilities: readonly string[];
  readonly dependencies: readonly ExtensionPackageDependency[];
  readonly topicContributions: unknown;
  readonly contributions: unknown;
  readonly packageFormat: number;
};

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

export type ExtensionStoreRoster = { readonly storeId: string; readonly revision: number; readonly extensions: readonly InstalledExtensionRecord[] };

export type ExtensionInstallResult = InstalledExtensionRecord;

export type ExtensionPackageEvidence = { readonly descriptorPack: Uint8Array; readonly receipt: Uint8Array };

export type ExtensionMaterializeInput = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly version: string;
  readonly wasmBytes: Uint8Array;
  readonly assets: ReadonlyMap<string, Uint8Array>;
  readonly outDir: string;
  readonly moduleDirectoryUrl: string;
  readonly materializeCtx: PluginWebMaterializeContext;
  readonly evidence: ExtensionPackageEvidence;
};

export type ExtensionMaterializer = (input: ExtensionMaterializeInput) => Promise<{ readonly moduleUrl: string }>;

export type ExtensionSourceEvent =
  | { readonly kind: "snapshot"; readonly extensions: readonly InstalledExtensionRecord[] }
  | { readonly kind: "installed"; readonly extensionId: string; readonly version: string; readonly installedAt: number; readonly moduleUrl: string }
  | { readonly kind: "uninstalled"; readonly extensionId: string };

export type ExtensionStore = {
  readonly installRoot: string;
  installFromBytes(bytes: Uint8Array, signal?: AbortSignal): Promise<ExtensionInstallResult>;
  installFromUrl(url: string, signal?: AbortSignal): Promise<ExtensionInstallResult>;
  uninstall(extensionId: string, signal?: AbortSignal): Promise<void>;
  roster(signal?: AbortSignal): Promise<ExtensionStoreRoster>;
  groupRoster(signal?: AbortSignal): Promise<ExtensionStoreRoster>;
  listInstalled(signal?: AbortSignal): Promise<readonly InstalledExtensionRecord[]>;
  withInstalledSnapshot<T>(read: (extensions: readonly InstalledExtensionRecord[]) => T, signal?: AbortSignal): Promise<T>;
};

type BackboneServerRequest = {
  readonly url?: string;
  readonly method?: string;
  readonly headers?: Readonly<Record<string, unknown>>;
  readonly on: (event: string, listener: (...args: unknown[]) => void) => void;
};
type BackboneServerResponse = {
  statusCode: number;
  once?(event: string, listener: () => void): unknown;
  setHeader(name: string, value: string): void;
  write(chunk: string): void;
  end(chunk?: string): void;
};
//#endregion 🔖️Types

//#region 🔖️Package
function packageContentHash(bytes: Uint8Array): string {
  return createHash("sha256").update(bytes).digest("hex");
}

class ExtensionPackageSizeRefusal extends Error {
  constructor() { super("Extension package size limit exceeded"); }
}

function requirePackageSize(size: number): void {
  if (size > MAX_EXTENSION_PACKAGE_BYTES) throw new ExtensionPackageSizeRefusal();
}

function requireAdvertisedPackageSize(value: unknown): void {
  if (typeof value === "string" && /^\d+$/u.test(value)) requirePackageSize(Number(value));
}

function unwrapSemioEnvelope(bytes: Uint8Array): Uint8Array {
  if (bytes.length < 12 || !SEMIO_BINARY_MAGIC.every((value, index) => bytes[index] === value)) {
    throw new Error("Extension package requires a Semio envelope");
  }
  const tokenLen = new DataView(bytes.buffer, bytes.byteOffset + 8, 4).getUint32(0, true);
  const payloadStart = 12 + tokenLen;
  if (payloadStart > bytes.length) throw new Error("truncated semio extension package envelope");
  if (new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(12, payloadStart)) !== EXTENSION_PACKAGE_ENVELOPE_TOKEN) throw new Error("Invalid extension package envelope token");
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

function buildExtensionZipPayload(manifest: ExtensionPackageManifestRecord, descriptor: Uint8Array, componentWasm: Uint8Array, assets: ReadonlyMap<string, Uint8Array>, evidence: ExtensionPackageEvidence): Uint8Array {
  installationDirectoryEmoji(manifest.directoryName);
  extensionPackageDependencies(manifest.dependencies, manifest.extends);
  if (componentWasm.length === 0) throw new Error("extension component.wasm is empty");
  if (manifest.packageFormat !== EXTENSION_PACKAGE_FORMAT) throw new Error(`invalid extension package format ${manifest.packageFormat}`);
  const manifestBytes = encodePackValue(manifest);
  verifyPackageEvidence(manifest, descriptor, componentWasm, evidence);
  const files = new Map<string, Uint8Array>([
    [EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI, manifestBytes],
    [EXTENSION_COMPONENT_FILE, componentWasm],
    [EXTENSION_DESCRIPTOR_FILE, descriptor],
    [EXTENSION_DESCRIPTOR_PACK, evidence.descriptorPack],
    [COMPONENT_RECEIPT_FILE, evidence.receipt],
  ]);
  const assetNames = [...assets.keys()].sort();
  for (const name of assetNames) {
    const payload = assets.get(name);
    if (!payload) continue;
    files.set(name.startsWith("assets/") ? name : `assets/${name}`, payload);
  }
  return encodeOwnedZip(files);
}

/** 🎁 Packages the exact descriptor pair and compiler receipt from a verified component model. */
export function packExtensionPackage(input: { readonly manifest: ExtensionPackageManifestRecord; readonly descriptor: Uint8Array; readonly componentWasm: Uint8Array; readonly evidence: ExtensionPackageEvidence; readonly assets?: ReadonlyMap<string, Uint8Array> }): Uint8Array {
  return wrapExtensionPackageEnvelope(buildExtensionZipPayload(input.manifest, input.descriptor, input.componentWasm, input.assets ?? new Map(), input.evidence));
}

function verifyPackageEvidence(manifest: ExtensionManifestRecord, descriptor: Uint8Array, wasm: Uint8Array, evidence: ExtensionPackageEvidence): void {
  if (!WEBASSEMBLY_MAGIC.every((value, index) => wasm[index] === value)) throw new Error("Extension package component is not a WebAssembly module");
  const pair = verifySemanticDescriptorPairBytesV1(descriptor, evidence.descriptorPack);
  const receipt = parseComponentReceiptV1(new TextDecoder("utf-8", { fatal: true }).decode(evidence.receipt));
  const described = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(descriptor)).manifest as Record<string, unknown>;
  const describedDependencies = extensionPackageDependencies(described.dependencies, manifest.extends);
  if (pair.role !== "extension" || pair.pluginId !== manifest.extensionId || pair.version !== manifest.version || pair.extends !== manifest.extends
    || !isDeepStrictEqual(describedDependencies, manifest.dependencies) || !isDeepStrictEqual(described.label, manifest.label)
    || !isDeepStrictEqual(described.capabilities ?? [], manifest.capabilities) || !isDeepStrictEqual(described.topicContributions ?? [], manifest.topicContributions)
    || !isDeepStrictEqual(described.contributions ?? [], manifest.contributions)
    || receipt.pluginId !== pair.pluginId || receipt.packageId !== pair.packageId || receipt.semanticDescriptorSha256 !== pair.semanticSha256
    || receipt.wasmBytes !== wasm.byteLength || receipt.wasmSha256 !== packageContentHash(wasm)) {
    throw new Error("Extension compiler receipt does not bind the package model");
  }
}

/** 🔓️ SHA-256 hex digest of the full `.sxt` bytes (matches install-store dedup). */
export function extensionPackageContentHash(bytes: Uint8Array): string {
  return packageContentHash(bytes);
}

function decodeExtensionManifest(manifestBytes: Uint8Array): ExtensionManifestRecord {
  const decoded = packValueToExactJson(decodePackValue(manifestBytes));
  if (!decoded || typeof decoded !== "object") throw new Error("extension manifest is not a pack object");
  const row = decoded as Record<string, unknown>;
  const extensionId = row.extensionId;
  installationDirectoryEmoji(row.directoryName);
  const fields = extensionPackageManifestSchema.required;
  if (Object.keys(row).length !== fields.length || fields.some(field => !Object.hasOwn(row, field)) || row.packageFormat !== EXTENSION_PACKAGE_FORMAT) throw new Error("Extension package manifest has unexpected fields or format");
  const label = parseLocalizedLabelV1(row.label, "extension manifest label");
  const version = row.version;
  const extendsHost = row.extends;
  if (typeof extensionId !== "string" || !extensionId) throw new Error("extension manifest missing extensionId");
  if (typeof version !== "string" || !version) throw new Error("extension manifest missing version");
  if (!EXTENSION_VERSION_PATTERN.test(version)) throw new Error(`extension manifest version ${JSON.stringify(version)} is not a version number`);
  if (typeof extendsHost !== "string" || !extendsHost) throw new Error("extension manifest missing host");
  if (!Array.isArray(row.capabilities) || !row.capabilities.every(value => typeof value === "string")) throw new Error("Extension package capability names are invalid");
  return {
    extensionId,
    directoryName: row.directoryName as string,
    label,
    version,
    extends: extendsHost,
    dependencies: extensionPackageDependencies(row.dependencies, extendsHost),
    capabilities: row.capabilities,
    topicContributions: row.topicContributions,
    contributions: row.contributions,
  };
}

/** 📦 Unpacks a Wave-1.A extension package (semio envelope + deflate zip) into wasm bytes, manifest, and optional assets. */
export function unpackExtensionPackage(bytes: Uint8Array): {
  readonly manifest: ExtensionManifestRecord;
  readonly wasmBytes: Uint8Array;
  readonly descriptorBytes: Uint8Array;
  readonly assets: Map<string, Uint8Array>;
  readonly packageHash: string;
  readonly evidence: ExtensionPackageEvidence;
} {
  requirePackageSize(bytes.byteLength);
  const packageHash = packageContentHash(bytes);
  const zipBytes = unwrapSemioEnvelope(bytes);
  const files = decodeOwnedZip(zipBytes);
  const manifestBytes =
    files.get(EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI) ??
    (() => {
      throw new Error(`extension package missing ${EXTENSION_MANIFEST_ZIP_ENTRY_EMOJI}`);
    })();
  const wasmBytes =
    files.get(EXTENSION_COMPONENT_FILE) ??
    (() => {
      throw new Error(`extension package missing ${EXTENSION_COMPONENT_FILE}`);
    })();
  const assets = new Map<string, Uint8Array>();
  for (const [name, payload] of files) {
    if (name.startsWith("assets/")) assets.set(name.slice("assets/".length), payload);
  }
  const manifest = decodeExtensionManifest(manifestBytes);
  const descriptorBytes = files.get(EXTENSION_DESCRIPTOR_FILE);
  if (!descriptorBytes) throw new Error(`extension package missing ${EXTENSION_DESCRIPTOR_FILE}`);
  const descriptorPack = files.get(EXTENSION_DESCRIPTOR_PACK), receipt = files.get(COMPONENT_RECEIPT_FILE);
  if (!descriptorPack || !receipt) throw new Error("Incomplete extension compiler evidence");
  const evidence = { descriptorPack, receipt };
  verifyPackageEvidence(manifest, descriptorBytes, wasmBytes, evidence);
  return { manifest, wasmBytes, descriptorBytes, assets, packageHash, evidence };
}
//#endregion 🔖️Package

//#region 🔖️Materializers
function writePackagePayload({ wasmBytes, assets, outDir }: ExtensionMaterializeInput): void {
  mkdirSync(outDir, { recursive: true });
  writeFileSync(join(outDir, EXTENSION_COMPONENT_FILE), wasmBytes);
  for (const [rel, payload] of assets) {
    const assetPath = join(outDir, "assets", rel);
    mkdirSync(dirname(assetPath), { recursive: true });
    writeFileSync(assetPath, payload);
  }
}

/** 🦀 Keeps raw `component.wasm` on disk for Wasmtime. */
export const nativeMaterialize: ExtensionMaterializer = async input => {
  writePackagePayload(input);
  return { moduleUrl: input.moduleDirectoryUrl + "/" + EXTENSION_COMPONENT_FILE };
};

/** 🌐 Materializes the component and its Preview2 support into one immutable browser generation. */
export const webMaterialize: ExtensionMaterializer = async input => {
  const { outDir, moduleDirectoryUrl, materializeCtx, evidence } = input;
  const { profile } = parseComponentReceiptV1(new TextDecoder("utf-8", { fatal: true }).decode(evidence.receipt));
  writePackagePayload(input);
  ensurePreview2ShimVendorAt(materializeCtx.preview2VendorDir, materializeCtx.repoRoot);
  const componentBase = "component_component";
  await transpilePluginComponentAsync(join(outDir, EXTENSION_COMPONENT_FILE), outDir, componentBase, { ...materializeCtx, mode: profile, ...(profile === "prototype" ? { optimize: false } : {}) });
  writeFileSync(join(outDir, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  writeFileSync(join(outDir, SHARD_WORKER_FILE), shardWorkerSource());
  writeFileSync(join(outDir, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(componentBase));
  return { moduleUrl: moduleDirectoryUrl + "/" + MODULE_BRIDGE_FILE };
};
//#endregion 🔖️Materializers

//#region 🔖️Store
function generationDirectoryUrl(directoryName: string, packageHash: string): string {
  installationDirectoryEmoji(directoryName);
  if (!PACKAGE_HASH_PATTERN.test(packageHash)) throw new Error("Invalid extension package digest");
  return EXTENSION_PACKAGE_ROUTE + "/" + directoryName + "/" + packageHash;
}

/** 🔗 Builds the canonical path of a module bound to exact installed package bytes. */
export function extensionGenerationModuleUrl(directoryName: string, packageHash: string, file: string): string {
  if (!file || file.startsWith(".") || /[/%?#\\\u0000]/u.test(file)) throw new Error("Invalid extension module filename");
  return generationDirectoryUrl(directoryName, packageHash) + "/" + file;
}

function packageDirectoryExists(path: string): boolean {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (stat && !stat.isDirectory()) throw new Error("Extension package directory must not follow a symlink or name a file");
  return stat !== undefined;
}

function readPackageMetadata(path: string): unknown {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat) return undefined;
  if (!stat.isFile()) throw new Error("Extension package metadata must be a regular file");
  return JSON.parse(readFileSync(path, "utf8"));
}

function readPackageOwner(directory: string): string | undefined {
  if (!packageDirectoryExists(directory)) return undefined;
  const owner = readPackageMetadata(join(directory, EXTENSION_OWNER_FILE));
  if (typeof owner !== "string" || !owner) throw new Error("Extension package directory is missing its public identity");
  return owner;
}

function readGeneration(directory: string, directoryName: string, packageHash: string, owner: string, allowMissingDescriptor = false): InstalledExtensionRecord | undefined {
  const generation = join(directory, packageHash);
  if (!packageDirectoryExists(generation)) return undefined;
  const record = readPackageMetadata(join(generation, EXTENSION_INSTALL_META)) as InstalledExtensionRecord | undefined;
  if (!record || Object.keys(record).sort().join(",") !== [...rosterSchema.properties.extensions.items.required].sort().join(",") || record.directoryName !== directoryName || record.extensionId !== owner || record.packageHash !== packageHash
    || typeof record.version !== "string" || !EXTENSION_VERSION_PATTERN.test(record.version) || typeof record.extends !== "string" || !record.extends || typeof record.moduleUrl !== "string" || !Number.isSafeInteger(record.installedAt) || record.installedAt <= 0) {
    throw new Error("Extension package generation identity mismatch");
  }
  parseLocalizedLabelV1(record.label, "extension package label");
  const prefix = generationDirectoryUrl(directoryName, packageHash) + "/";
  const file = record.moduleUrl.slice(prefix.length);
  if (record.moduleUrl !== extensionGenerationModuleUrl(directoryName, packageHash, file)
    || !lstatSync(join(generation, file), { throwIfNoEntry: false })?.isFile()
    || !allowMissingDescriptor && !lstatSync(join(generation, EXTENSION_DESCRIPTOR_FILE), { throwIfNoEntry: false })?.isFile()
) {
    throw new Error("Incomplete extension package generation");
  }
  return record;
}

/** 🔎 Reads the committed package receipt at the exact generation named in a request. */
export function readInstalledExtensionGeneration(installRoot: string, directoryName: string, packageHash: string): InstalledExtensionRecord | undefined {
  generationDirectoryUrl(directoryName, packageHash);
  if (!packageDirectoryExists(installRoot) || !packageDirectoryExists(join(installRoot, EXTENSION_PACKAGE_DIRECTORY))) return undefined;
  const directory = join(installRoot, EXTENSION_PACKAGE_DIRECTORY, directoryName);
  const owner = readPackageOwner(directory);
  return owner ? readGeneration(directory, directoryName, packageHash, owner) : undefined;
}

function readRoster(installRoot: string, allowMissingDescriptor = false): ExtensionStoreRoster | undefined {
  const packages = join(installRoot, EXTENSION_PACKAGE_DIRECTORY);
  if (!packageDirectoryExists(installRoot) || !packageDirectoryExists(packages)) return undefined;
  const value = readPackageMetadata(join(packages, EXTENSION_ROSTER_FILE));
  if (value === undefined) {
    if (readdirSync(packages, { withFileTypes: true }).some(entry => entry.isDirectory() && !entry.name.startsWith("."))) throw new Error("Extension roster is missing");
    return undefined;
  }
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Invalid extension roster");
  const roster = value as ExtensionStoreRoster;
  if (Object.keys(value).sort().join(",") !== [...rosterSchema.required].sort().join(",") || typeof roster.storeId !== "string" || !new RegExp(rosterSchema.properties.storeId.pattern, "u").test(roster.storeId) || !Number.isSafeInteger(roster.revision) || roster.revision < 0 || !Array.isArray(roster.extensions) || roster.extensions.length > rosterSchema.properties.extensions.maxItems) throw new Error("Invalid extension roster");
  const identities = new Set<string>(), directories = new Set<string>();
  for (const record of roster.extensions) {
    if (!record || typeof record !== "object" || typeof record.directoryName !== "string" || typeof record.extensionId !== "string" || typeof record.packageHash !== "string" || identities.has(record.extensionId) || directories.has(record.directoryName)) throw new Error("Invalid extension roster member");
    const directory = join(packages, record.directoryName);
    const owner = readPackageOwner(directory);
    const generation = owner ? readGeneration(directory, record.directoryName, record.packageHash, owner, allowMissingDescriptor) : undefined;
    if (!generation || !isDeepStrictEqual(generation, record)) throw new Error("Extension roster does not match generation receipt");
    identities.add(record.extensionId); directories.add(record.directoryName);
  }
  if (roster.extensions.some((record, index) => index > 0 && roster.extensions[index - 1]!.extensionId >= record.extensionId)) throw new Error("Extension roster is not ordered");
  return roster;
}

function writeRoster(installRoot: string, roster: ExtensionStoreRoster): void {
  const packages = join(installRoot, EXTENSION_PACKAGE_DIRECTORY);
  const temporary = join(packages, ".roster-" + randomBytes(16).toString("hex"));
  try {
    const file = openSync(temporary, "wx");
    try { writeFileSync(file, JSON.stringify(roster) + "\n"); fsyncSync(file); } finally { closeSync(file); }
    renameSync(temporary, join(packages, EXTENSION_ROSTER_FILE));
    if (process.platform !== "win32") {
      const directory = openSync(packages, "r");
      try { fsyncSync(directory); } finally { closeSync(directory); }
    }
  } finally { rmSync(temporary, { force: true }); }
}

/** 📍 Resolves the current extension from the authoritative roster. */
export function readCurrentInstalledExtension(installRoot: string, directoryName: string): InstalledExtensionRecord | undefined {
  installationDirectoryEmoji(directoryName);
  return readRoster(installRoot)?.extensions.find(record => record.directoryName === directoryName);
}

function scanInstalledExtensions(installRoot: string): InstalledExtensionRecord[] {
  const roster = readRoster(installRoot);
  if (!roster) throw new Error("Extension roster disappeared");
  return [...roster.extensions];
}

/** 🧲️ Reads one exact roster and reports each generation’s verified group metadata or refusal. */
export async function readExtensionStoreGroups(store: ExtensionStore, signal?: AbortSignal) {
  const roster = await store.groupRoster(signal);
  const groups: { extensionId: string; packageHash: string; tags: readonly string[]; dependencies: readonly ExtensionPackageDependency[] }[] = [];
  const failures: { extensionId: string; packageHash: string; error: string }[] = [];
  for (const record of roster.extensions) {
    signal?.throwIfAborted();
    const identity = { extensionId: record.extensionId, packageHash: record.packageHash };
    try { groups.push({ ...identity, ...installedExtensionMetadata(join(store.installRoot, EXTENSION_PACKAGE_DIRECTORY, record.directoryName, record.packageHash), record) }); }
    catch (error) { signal?.throwIfAborted(); failures.push({ ...identity, error: [...(error instanceof Error ? error.message : String(error))].slice(0, groupSchema.properties.failures.items.properties.error.maxLength).join("") || "Invalid extension metadata" }); }
    if ((groups.length + failures.length) % 8 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0));
  }
  signal?.throwIfAborted();
  return { roster, groups, failures };
}

function writeWatchMarker(installRoot: string, event: ExtensionSourceEvent): void {
  mkdirSync(installRoot, { recursive: true });
  writeFileSync(join(installRoot, EXTENSION_WATCH_MARKER), JSON.stringify({ ...event, emittedAt: Date.now() }) + "\n");
}

/** 🏪 Creates a package store rooted at `installRoot` for the supplied host materializer. */
export function createExtensionStore(options: { readonly installRoot: string; readonly repoRoot: string; readonly materializer: ExtensionMaterializer; readonly mutate?: <T>(work: () => Promise<T>) => Promise<T> }): ExtensionStore {
  const { repoRoot, materializer } = options;
  const installRoot = resolve(options.installRoot);
  const packages = join(installRoot, EXTENSION_PACKAGE_DIRECTORY);
  const leases = join(packages, ".l");

  async function withStoreLease<T>(mode: "shared" | "exclusive", work: () => Promise<T>, signal = new AbortController().signal): Promise<T> {
    packageDirectoryExists(installRoot);
    packageDirectoryExists(packages);
    packageDirectoryExists(leases);
    const lease = await acquireResourceLease({ directory: leases, resource: "extension-store:publication", mode, signal });
    try { signal.throwIfAborted(); return await work(); }
    finally { lease.release(); }
  }

  function ensureRoster(): ExtensionStoreRoster {
    const current = readRoster(installRoot);
    if (current) return current;
    const roster = { storeId: randomBytes(16).toString("hex"), revision: 0, extensions: [] };
    writeRoster(installRoot, roster);
    return roster;
  }

  function publish<T>(work: () => Promise<T>, signal?: AbortSignal): Promise<T> {
    return withStoreLease("exclusive", () => options.mutate ? options.mutate(async () => { ensureRoster(); return work(); }) : (ensureRoster(), work()), signal);
  }

  async function roster(signal?: AbortSignal, allowMissingDescriptor = false): Promise<ExtensionStoreRoster> {
    signal?.throwIfAborted();
    const current = await withStoreLease("shared", async () => readRoster(installRoot, allowMissingDescriptor), signal);
    if (current) return current;
    await withStoreLease("exclusive", async () => { ensureRoster(); }, signal);
    return withStoreLease("shared", async () => readRoster(installRoot, allowMissingDescriptor) ?? (() => { throw new Error("Extension roster disappeared"); })(), signal);
  }

  async function withInstalledSnapshot<T>(read: (extensions: readonly InstalledExtensionRecord[]) => T, signal?: AbortSignal): Promise<T> {
    signal?.throwIfAborted();
    await roster(signal);
    return withStoreLease("shared", async () => read(scanInstalledExtensions(installRoot)), signal);
  }

  function inspectOwner(directoryName: string, extensionId: string): string | undefined {
    const owner = readPackageOwner(join(packages, directoryName));
    if (owner && owner !== extensionId) throw new Error("Extension directory is not owned by this public identity");
    const siblings = readdirSync(packages).filter(name => name !== directoryName && !name.startsWith("."));
    if (installationDirectoryCollision(parseInstallationDirectoryV1(directoryName), siblings)) throw new Error("Extension directory conflicts with a sibling emoji");
    if (siblings.some(name => readPackageOwner(join(packages, name)) === extensionId)) throw new Error("Extension identity already owns a different directory");
    return owner;
  }

  async function materializeInstalled({ manifest, wasmBytes, descriptorBytes, assets, packageHash, evidence }: ReturnType<typeof unpackExtensionPackage>, signal?: AbortSignal): Promise<ExtensionInstallResult> {
    signal?.throwIfAborted();
    const { directoryName, extensionId, version, label, extends: extendsHost } = manifest;
    const moduleDirectoryUrl = generationDirectoryUrl(directoryName, packageHash);
    const directory = join(packages, directoryName);
    const existing = await withStoreLease("shared", async () => {
      const owner = inspectOwner(directoryName, extensionId);
      return owner ? readGeneration(directory, directoryName, packageHash, owner) : undefined;
    }, signal);
    const staging = mkdtempSync(join(packages, ".staging-"));
    const outDir = join(staging, packageHash);
    try {
      let candidate: InstalledExtensionRecord | undefined;
      if (!existing) {
        mkdirSync(outDir);
        const materializeCtx: PluginWebMaterializeContext = { repoRoot, preview2VendorDir: join(outDir, "wasi"), ...(signal ? { signal } : {}) };
        const { moduleUrl } = await materializer({ extensionId, directoryName, version, wasmBytes, assets, outDir, moduleDirectoryUrl, materializeCtx, evidence });
        signal?.throwIfAborted();
        candidate = { extensionId, directoryName, version, label, extends: extendsHost, moduleUrl, packageHash, installedAt: Date.now() };
        writeFileSync(join(outDir, EXTENSION_DESCRIPTOR_FILE), descriptorBytes);
        writeFileSync(join(outDir, COMPONENT_RECEIPT_FILE), evidence.receipt);
        writeFileSync(join(outDir, EXTENSION_DESCRIPTOR_PACK), evidence.descriptorPack);
        writeFileSync(join(outDir, EXTENSION_INSTALL_META), JSON.stringify(candidate) + "\n");
        readGeneration(staging, directoryName, packageHash, extensionId);
      }
      return await publish(async () => {
        signal?.throwIfAborted();
        const owner = inspectOwner(directoryName, extensionId);
        const current = readCurrentInstalledExtension(installRoot, directoryName);
        if (current?.packageHash === packageHash) return current;
        const generation = owner ? readGeneration(directory, directoryName, packageHash, owner) : undefined;
        const record = generation ?? candidate;
        if (!record) throw new Error("Extension package generation disappeared during installation");

        const roster = ensureRoster();
        if (roster.revision >= Number.MAX_SAFE_INTEGER) throw new Error("Extension roster revision exhausted");
        const extensions = [...roster.extensions.filter(row => row.extensionId !== extensionId), record].sort((a, b) => a.extensionId < b.extensionId ? -1 : a.extensionId > b.extensionId ? 1 : 0);
        if (extensions.length > rosterSchema.properties.extensions.maxItems) throw new Error("Extension roster exceeds its member limit");
        if (!owner) writeFileSync(join(staging, EXTENSION_OWNER_FILE), JSON.stringify(extensionId) + "\n");
        writeWatchMarker(installRoot, { kind: "installed", extensionId, version, installedAt: record.installedAt, moduleUrl: record.moduleUrl });
        if (owner) {
          if (!generation) renameSync(outDir, join(directory, packageHash));
        } else {
          renameSync(staging, directory);
        }
        writeRoster(installRoot, { ...roster, revision: roster.revision + 1, extensions });
        return record;
      }, signal);
    } finally {
      rmSync(staging, { recursive: true, force: true });
    }
  }

  return {
    installRoot,
    async installFromBytes(bytes, signal) {
      signal?.throwIfAborted();
      return materializeInstalled(unpackExtensionPackage(bytes), signal);
    },
    async installFromUrl(url, signal) {
      const response = await fetch(url, signal ? { signal } : undefined);
      if (!response.ok) {
        void response.body?.cancel().catch(() => {});
        throw new Error(`extension download failed (${response.status}) for ${url}`);
      }
      const bytes = await readExtensionDownload(response, signal);
      return this.installFromBytes(bytes, signal);
    },
    async uninstall(extensionId, signal) {
      return publish(async () => {
        signal?.throwIfAborted();
        const installed = scanInstalledExtensions(installRoot).filter(entry => entry.extensionId === extensionId);
        if (installed.length > 1) throw new Error("Extension identity owns multiple directories");
        if (!installed[0]) return;
        writeWatchMarker(installRoot, { kind: "uninstalled", extensionId });
        const roster = ensureRoster();
        if (roster.revision >= Number.MAX_SAFE_INTEGER) throw new Error("Extension roster revision exhausted");
        writeRoster(installRoot, { ...roster, revision: roster.revision + 1, extensions: roster.extensions.filter(row => row.extensionId !== extensionId) });
      }, signal);
    },
    roster,
    groupRoster: signal => roster(signal, true),
    listInstalled: signal => withInstalledSnapshot(extensions => extensions, signal),
    withInstalledSnapshot,
  };
}

/** 🗂️ Default dev install directory beside `🔌️plugin-modules`. */
export function defaultExtensionInstallRoot(repoRoot: string): string {
  return join(repoRoot, "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️extension-modules");
}
//#endregion 🔖️Store

async function readExtensionDownload(response: Response, signal?: AbortSignal): Promise<Buffer> {
  const reader = response.body?.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    requireAdvertisedPackageSize(response.headers.get("content-length"));
    while (reader) {
      signal?.throwIfAborted();
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      requirePackageSize(total);
      chunks.push(value);
    }
    return Buffer.concat(chunks, total);
  } finally {
    if (reader) {
      void reader.cancel().catch(() => {});
      reader.releaseLock();
    }
  }
}

function readRequestBody(req: BackboneServerRequest, signal: AbortSignal): Promise<Buffer> {
  signal.throwIfAborted();
  requireAdvertisedPackageSize(req.headers?.["content-length"]);
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    let total = 0;
    let finished = false;
    const fail = (error: unknown) => { finish(); chunks.length = 0; reject(error); };
    const abort = () => fail(signal.reason);
    const finish = () => { finished = true; signal.removeEventListener("abort", abort); };
    signal.addEventListener("abort", abort, { once: true });
    req.on("data", (chunk) => {
      if (finished) return;
      const bytes = Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk as Uint8Array);
      total += bytes.byteLength;
      try { requirePackageSize(total); } catch (error) { fail(error); return; }
      chunks.push(bytes);
    });
    req.on("end", () => { if (!finished) { finish(); resolve(Buffer.concat(chunks, total)); } });
    req.on("error", fail);
  });
}

function packageFileRequest(url: string, repoRoot: string, installRoot: string): string[] | undefined {
  const raw = url.split(/[?#]/u, 1)[0] ?? "";
  let path: string;
  try { path = decodeURIComponent(raw); } catch { return undefined; }
  const physical = resolve(installRoot, EXTENSION_PACKAGE_DIRECTORY).replaceAll("\\", "/");
  const workspace = relative(repoRoot, physical).replaceAll("\\", "/");
  const fsPath = "/@fs/" + physical.replace(/^\//u, "");
  const prefixes = [EXTENSION_PACKAGE_ROUTE, physical, fsPath, "/@fs/" + physical];
  if (!workspace.startsWith("..") && workspace && !workspace.startsWith("/")) prefixes.push("/" + workspace);
  while (path.startsWith("/@id/")) path = path.slice("/@id".length);
  const prefix = prefixes.find(value => path === value || path.startsWith(value + "/"));
  if (!prefix) return undefined;
  const segments = path.slice(prefix.length + 1).split("/");
  if (/%(?:2f|5c)/iu.test(raw) || segments.some(part => !part || part.startsWith(".") || /[\\%\u0000-\u001f\u007f]/u.test(part))) return [];
  return segments;
}

function installedPackageFile(installRoot: string, segments: string[]): boolean {
  const [directoryName, packageHash, ...files] = segments;
  if (!directoryName || !packageHash || files.length === 0) return false;
  const generation = readInstalledExtensionGeneration(installRoot, directoryName, packageHash);
  if (!generation) return false;
  let path = join(installRoot, EXTENSION_PACKAGE_DIRECTORY, directoryName, packageHash);
  for (const directory of files.slice(0, -1)) {
    path = join(path, directory);
    if (!packageDirectoryExists(path)) return false;
  }
  return lstatSync(join(path, files[files.length - 1]!), { throwIfNoEntry: false })?.isFile() === true;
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
  let stopWatching: (() => void) | undefined;
  return {
    name: "semio-extension-store",
    enforce: "pre" as const,
    closeBundle() { stopWatching?.(); stopWatching = undefined; },
    configureServer(server: { middlewares: { use: (handler: (req: BackboneServerRequest, res: BackboneServerResponse, next: () => void) => void) => void }; httpServer?: HttpServer | null }) {
      stopWatching?.();
      const mux = options.streams(server.httpServer);
      const watching = new AbortController();
      const snapshot = async () => {
        const roster = await store.roster(watching.signal);
        const extensions = [];
        for (const record of roster.extensions) {
          watching.signal.throwIfAborted();
          extensions.push({ ...record, ...installedExtensionMetadata(join(store.installRoot, EXTENSION_PACKAGE_DIRECTORY, record.directoryName, record.packageHash), record) });
          if (extensions.length % 8 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0));
        }
        watching.signal.throwIfAborted();
        return { kind: "snapshot", epoch: roster.storeId, revision: roster.revision, extensions: extensions as unknown as StreamMuxJsonV1 };
      };
      const unregister = mux.route(DEV_STREAM_ROUTES.extensionModules, {
        admit: (key) => key === "",
        snapshot,
      });
      mkdirSync(store.installRoot, { recursive: true });
      let debounceTimer: ReturnType<typeof setTimeout> | undefined;
      const scheduleSnapshot = () => {
        if (watching.signal.aborted) return;
        if (debounceTimer) clearTimeout(debounceTimer);
        debounceTimer = setTimeout(() => {
          void snapshot().then(event => {
            if (!watching.signal.aborted) mux.publish(DEV_STREAM_ROUTES.extensionModules, "", event);
          }, () => scheduleSnapshot());
        }, FOLDER_WATCH_DEBOUNCE_MS);
      };
      const watcher = watch(store.installRoot, (_eventType, filename) => {
        if (filename !== null && filename !== EXTENSION_WATCH_MARKER) return;
        scheduleSnapshot();
      });
      stopWatching = () => {
        watching.abort();
        watcher.close();
        unregister();
        if (debounceTimer !== undefined) clearTimeout(debounceTimer);
      };
      server.middlewares.use(async (req, res, next) => {
        const packageFile = packageFileRequest(req.url ?? "", options.repoRoot, store.installRoot);
        if (packageFile !== undefined) {
          try { if (installedPackageFile(store.installRoot, packageFile)) return next(); } catch { }
          res.statusCode = 404;
          res.setHeader("cache-control", "no-store");
          res.end();
          return;
        }
        const requestPath = moduleRoutePath(req.url ?? "");
        if (requestPath !== EXTENSION_INSTALL_PATH) return next();
        const cancellation = new AbortController();
        res.once?.("close", () => cancellation.abort());
        try {
          if (req.method === "HEAD") {
            res.statusCode = 204;
            res.setHeader("cache-control", "no-store");
            res.end();
            return;
          }
          if (req.method === "GET") {
            res.statusCode = 200;
            res.setHeader("content-type", "application/json");
            res.setHeader("cache-control", "no-store");
            const query = new URL(req.url ?? "", "http://localhost").searchParams;
            const result = query.get("groups") === "1" ? await readExtensionStoreGroups(store, cancellation.signal) : query.get("roster") === "1" ? await store.roster(cancellation.signal) : await store.listInstalled(cancellation.signal);
            res.end(JSON.stringify(result));
            return;
          }
          if (req.method === "DELETE") {
            const extensionId = new URL(req.url ?? "", "http://localhost").searchParams.get("extensionId");
            if (!extensionId) throw new Error("extensionId query parameter is required");
            await store.uninstall(extensionId, cancellation.signal);
            res.statusCode = 200;
            res.setHeader("content-type", "application/json");
            res.end(JSON.stringify({ extensionId }));
            return;
          }
          if (req.method !== "POST") return next();
          const contentType = req.headers?.["content-type"];
          let result: ExtensionInstallResult;
          if (typeof contentType === "string" && contentType.includes("application/json")) {
            const body = JSON.parse((await readRequestBody(req, cancellation.signal)).toString("utf8")) as { url?: string };
            if (!body.url) throw new Error("JSON body must include { url }");
            result = await store.installFromUrl(body.url, cancellation.signal);
          } else {
            const bytes = await readRequestBody(req, cancellation.signal);
            if (bytes.length === 0) throw new Error("empty extension package body");
            result = await store.installFromBytes(new Uint8Array(bytes), cancellation.signal);
          }
          res.statusCode = 200;
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify(result));
        } catch (error) {
          if (cancellation.signal.aborted) return;
          res.statusCode = error instanceof ExtensionPackageSizeRefusal ? 413 : 400;
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify({ error: error instanceof Error ? error.message : String(error) }));
        }
      });
    },
  };
}
//#endregion 🔌️ExtensionStoreVitePlugin

