import { versionSatisfies } from "@semio-tech/framework-kernel/plugin-graph";
import { validPluginTags } from "../../../../../../../🔨️modules/🛂️manifest/🏷️plugin-tags/🟦️.ts";
/** 🧩️ Shared trusted plugin module wire contract for publishers and clients. */
import schemaModule from "./🔣️.json" with { type: "json" };
import { MODULE_BRIDGE_FILE, MODULE_VENDOR_DIRECTORY } from "../📋️data/🟦️.ts";
import { COMPONENT_RECEIPT_FILE } from "@semio-tech/framework-plugin/describe/component-receipt/schema";
import { TrustedPluginModuleRefusalV1, utf8OrderV1, type TrustedPluginModulePathV1, type TrustedPluginModuleFileV1, type TrustedPluginModuleBundleV1, type TrustedPluginModuleIndexEntryV1, type TrustedPluginModuleIndexV1, type TrustedPluginModuleSourceV1 } from "@semio-tech/framework/plugin-module";

const defs = schemaModule.$defs;
const bundleProperties = defs.TrustedPluginModuleBundleV1.properties;
const indexEntryProperties = defs.TrustedPluginModuleIndexEntryV1.properties;

export const TRUSTED_PLUGIN_MODULE_SCHEMA: string = bundleProperties.schema.const;
export const TRUSTED_PLUGIN_MODULE_INDEX_SCHEMA: string = defs.TrustedPluginModuleIndexV1.properties.schema.const;
export const TRUSTED_PLUGIN_MODULE_BUNDLE_MAX_BYTES: number = defs.TrustedPluginModuleIndexEntryV1.properties.bundleByteLength.maximum;
export const TRUSTED_PLUGIN_MODULE_FILE_MAX_BYTES: number = defs.TrustedPluginModuleFileV1.properties.byteLength.maximum;
export const TRUSTED_PLUGIN_MODULE_INDEX_MAX_MODULES: number = defs.TrustedPluginModuleIndexV1.properties.modules.maxItems;
export const TRUSTED_PLUGIN_MODULE_DESCRIPTOR_JSON_FILE = "🔣️.json";
export const TRUSTED_PLUGIN_MODULE_DESCRIPTOR_PACK_FILE = "🛂️.descriptor.semio";
/** 🧾️ The canonical `ComponentReceiptV1` a module carries beside its entry: the package's own receipt. */
export const TRUSTED_PLUGIN_MODULE_RECEIPT_FILE = COMPONENT_RECEIPT_FILE;
const IDENTITY_MAX_BYTES: number = defs.PluginModuleIdentityV1.maxLength;
const PATH_MAX_CHARS: number = defs.TrustedPluginModulePathV1.maxLength;
const PATH_PATTERN = new RegExp(defs.TrustedPluginModulePathV1.pattern, "u");
const DIRECTORY_MAX_CHARS: number = bundleProperties.moduleDirectory.maxLength;
const DIRECTORY_PATTERN = new RegExp(bundleProperties.moduleDirectory.pattern, "u");
const DIGEST_PATTERN = new RegExp(defs.PluginModuleDigestV1.pattern, "u");
const FILES_MIN: number = bundleProperties.files.minItems;
const FILES_MAX: number = bundleProperties.files.maxItems;
const dependencyProperties = indexEntryProperties.dependencies.items;
const DEPENDENCIES_MAX: number = indexEntryProperties.dependencies.maxItems;
const DEPENDENCY_VERSION_PATTERN = new RegExp(dependencyProperties.properties.version.pattern, "u");
const DIALECT_KINDS_MAX: number = indexEntryProperties.dialectArtifactKinds.maxItems;
const BUNDLE_KEYS: readonly string[] = defs.TrustedPluginModuleBundleV1.required;
const FILE_KEYS: readonly string[] = defs.TrustedPluginModuleFileV1.required;
const INDEX_KEYS: readonly string[] = defs.TrustedPluginModuleIndexV1.required;
const INDEX_ENTRY_KEYS: readonly string[] = defs.TrustedPluginModuleIndexEntryV1.required;

const refuse = (reason: string): never => {
  throw new TrustedPluginModuleRefusalV1(`trusted plugin module ${reason}`);
};

const utf8 = new TextEncoder();

function exactRecord(value: unknown, keys: readonly string[], optional: readonly string[] = []): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value)) return refuse("record is not an object");
  const record = value as Record<string, unknown>;
  if (!keys.every(key => Object.hasOwn(record, key)) || Object.keys(record).some(key => !keys.includes(key) && !optional.includes(key))) return refuse("record fields differ from the schema");
  return record;
}

function validIdentity(value: unknown): value is string {
  return typeof value === "string" && value.length > 0 && utf8.encode(value).length <= IDENTITY_MAX_BYTES && value.trim() === value;
}

function validPackageId(value: unknown): value is string {
  if (!validIdentity(value) || !value.startsWith("semio:")) return false;
  const name = value.slice("semio:".length);
  return name.length > 0 && !name.startsWith("-") && !name.endsWith("-") && !name.includes("--") && /^[a-z0-9-]+$/u.test(name);
}

const validDigest = (value: unknown): value is string => typeof value === "string" && DIGEST_PATTERN.test(value);
const validLength = (value: unknown, maximum: number): value is number => typeof value === "number" && Number.isSafeInteger(value) && value >= 1 && value <= maximum;

/** 📛️ `TrustedPluginModulePathV1`: 1–16 segments, none empty, `.`, `..` or URL-significant. */
export function validTrustedPluginModulePathV1(value: unknown): value is string {
  return typeof value === "string" && [...value].length <= PATH_MAX_CHARS && PATH_PATTERN.test(value);
}

function validFile(value: unknown): TrustedPluginModuleFileV1 {
  const record = exactRecord(value, FILE_KEYS);
  if (!validTrustedPluginModulePathV1(record.path) || !validLength(record.byteLength, TRUSTED_PLUGIN_MODULE_FILE_MAX_BYTES) || !validDigest(record.sha256) || !validDigest(record.blake3)) return refuse("file record is invalid");
  return Object.freeze({ path: record.path, byteLength: record.byteLength, sha256: record.sha256, blake3: record.blake3 });
}

/** 🧩️ Checks every rule of one manifest value and binds it to the package it claims to derive from. */
export function validateTrustedPluginModuleBundleV1(value: unknown, source: TrustedPluginModuleSourceV1): TrustedPluginModuleBundleV1 {
  const record = exactRecord(value, BUNDLE_KEYS);
  if (record.schema !== TRUSTED_PLUGIN_MODULE_SCHEMA || !validIdentity(record.pluginId) || !validPackageId(record.packageId) || !validIdentity(record.version) || !validDigest(record.sourceComponentSha256) || !validDigest(record.sourceDescriptorByteSha256))
    return refuse("identity or schema is invalid");
  if (typeof record.moduleDirectory !== "string" || [...record.moduleDirectory].length > DIRECTORY_MAX_CHARS || !DIRECTORY_PATTERN.test(record.moduleDirectory) || !validTrustedPluginModulePathV1(record.entry)) return refuse("directory or entry is not a canonical path");
  if (!Array.isArray(record.files) || record.files.length < FILES_MIN || record.files.length > FILES_MAX) return refuse("file count is out of bounds");
  const files = record.files.map(validFile);
  const directory = `${record.moduleDirectory}/`, vendor = `${MODULE_VENDOR_DIRECTORY}/`;
  if (files.some((file) => !file.path.startsWith(directory) && !file.path.startsWith(vendor))) return refuse("file lies outside its module directory and the vendor root");
  if (files.some((file, index) => index > 0 && utf8OrderV1(files[index - 1]!.path, file.path) >= 0)) return refuse("files are not in strictly ascending byte order");
  const file = (name: string) => files.find((candidate) => candidate.path === `${directory}${name}`);
  if (record.entry !== `${directory}${MODULE_BRIDGE_FILE}` || !file(MODULE_BRIDGE_FILE) || !file(TRUSTED_PLUGIN_MODULE_DESCRIPTOR_JSON_FILE)) return refuse("entry or JSON descriptor is missing");
  if (file(TRUSTED_PLUGIN_MODULE_DESCRIPTOR_PACK_FILE)?.sha256 !== record.sourceDescriptorByteSha256) return refuse("packed descriptor is not the package's own descriptor");
  if (file(TRUSTED_PLUGIN_MODULE_RECEIPT_FILE)?.sha256 !== source.receiptSha256) return refuse("component receipt is not the package's own receipt");
  if (record.pluginId !== source.pluginId || record.packageId !== source.packageId || record.version !== source.version || record.sourceComponentSha256 !== source.componentSha256 || record.sourceDescriptorByteSha256 !== source.descriptorByteSha256)
    return refuse("was not derived from its package");
  return Object.freeze({
    schema: record.schema,
    pluginId: record.pluginId,
    packageId: record.packageId,
    version: record.version,
    sourceComponentSha256: record.sourceComponentSha256,
    sourceDescriptorByteSha256: record.sourceDescriptorByteSha256,
    moduleDirectory: record.moduleDirectory,
    entry: record.entry,
    files: Object.freeze(files),
  });
}

/** 📤️ The canonical manifest bytes: compact JSON in schema field order and one trailing newline. */
export function encodeTrustedPluginModuleBundleV1(bundle: TrustedPluginModuleBundleV1): Uint8Array {
  const ordered = {
    schema: bundle.schema,
    pluginId: bundle.pluginId,
    packageId: bundle.packageId,
    version: bundle.version,
    sourceComponentSha256: bundle.sourceComponentSha256,
    sourceDescriptorByteSha256: bundle.sourceDescriptorByteSha256,
    moduleDirectory: bundle.moduleDirectory,
    entry: bundle.entry,
    files: bundle.files.map((file) => ({ path: file.path, byteLength: file.byteLength, sha256: file.sha256, blake3: file.blake3 })),
  };
  return utf8.encode(`${JSON.stringify(ordered)}\n`);
}

/** 📖️ Decodes one manifest, requiring the exact canonical bytes its own encoding produces. */
export function decodeTrustedPluginModuleBundleV1(bytes: Uint8Array, source: TrustedPluginModuleSourceV1): TrustedPluginModuleBundleV1 {
  if (bytes.byteLength === 0 || bytes.byteLength > TRUSTED_PLUGIN_MODULE_BUNDLE_MAX_BYTES) return refuse("manifest exceeds its bound");
  let value: unknown;
  try {
    value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  } catch {
    return refuse("manifest is not UTF-8 JSON");
  }
  const bundle = validateTrustedPluginModuleBundleV1(value, source);
  const canonical = encodeTrustedPluginModuleBundleV1(bundle);
  if (canonical.byteLength !== bytes.byteLength || canonical.some((byte, index) => byte !== bytes[index])) return refuse("manifest is not canonical");
  return bundle;
}

/** 📇️ Checks every rule of one generation index: canonical entries in strictly ascending plugin order. */
export function validateTrustedPluginModuleIndexV1(value: unknown): TrustedPluginModuleIndexV1 {
  const record = exactRecord(value, INDEX_KEYS);
  if (record.schema !== TRUSTED_PLUGIN_MODULE_INDEX_SCHEMA || !validDigest(record.generationId) || !Array.isArray(record.modules) || record.modules.length > TRUSTED_PLUGIN_MODULE_INDEX_MAX_MODULES) return refuse("index shape is invalid");
  const modules = record.modules.map((candidate): TrustedPluginModuleIndexEntryV1 => {
    const entry = exactRecord(candidate, INDEX_ENTRY_KEYS, ["tags"]);
    let tags: readonly string[] | undefined;
    if (Object.hasOwn(entry, "tags")) {
      if (!validPluginTags(entry.tags)) return refuse("index entry tags are invalid");
      tags = Object.freeze([...entry.tags]);
    }
    if (!Array.isArray(entry.dependencies) || entry.dependencies.length > DEPENDENCIES_MAX) return refuse("index dependencies are invalid");
    const dependencyIds = new Set<string>();
    const dependencies = entry.dependencies.map(value => {
      const { pluginId, version } = exactRecord(value, dependencyProperties.required);
      if (!validIdentity(pluginId) || typeof version !== "string" || version.length > dependencyProperties.properties.version.maxLength || !DEPENDENCY_VERSION_PATTERN.test(version) || !versionSatisfies(version.slice(1), version) || dependencyIds.has(pluginId)) {
        return refuse("index dependency is invalid");
      }
      dependencyIds.add(pluginId);
      return Object.freeze({ pluginId, version });
    });
    const dialects = entry.dialectArtifactKinds;
    if (
      !validIdentity(entry.pluginId) ||
      !validPackageId(entry.packageId) ||
      !validIdentity(entry.version) ||
      !validDigest(entry.componentSha256) ||
      !validDigest(entry.descriptorByteSha256) ||
      !validDigest(entry.receiptSha256) ||
      !validDigest(entry.bundleSha256) ||
      !validLength(entry.bundleByteLength, TRUSTED_PLUGIN_MODULE_BUNDLE_MAX_BYTES) ||
      !validTrustedPluginModulePathV1(entry.entry) ||
      !Array.isArray(dialects) ||
      dialects.length > DIALECT_KINDS_MAX ||
      !dialects.every(validIdentity) ||
      dialects.some((kind, index) => index > 0 && utf8OrderV1(dialects[index - 1] as string, kind as string) >= 0) ||
      (entry.extendsPluginId !== null && (!validIdentity(entry.extendsPluginId) || !dependencyIds.has(entry.extendsPluginId)))
    )
      return refuse("index entry is invalid");
    return Object.freeze({
      pluginId: entry.pluginId,
      packageId: entry.packageId,
      version: entry.version,
      componentSha256: entry.componentSha256,
      descriptorByteSha256: entry.descriptorByteSha256,
      receiptSha256: entry.receiptSha256,
      dependencies: Object.freeze(dependencies),
      ...(tags === undefined ? {} : { tags }),
      dialectArtifactKinds: Object.freeze([...(dialects as string[])]),
      extendsPluginId: entry.extendsPluginId as string | null,
      bundleSha256: entry.bundleSha256,
      bundleByteLength: entry.bundleByteLength,
      entry: entry.entry,
    });
  });
  if (modules.some((entry, index) => index > 0 && utf8OrderV1(modules[index - 1]!.pluginId, entry.pluginId) >= 0)) return refuse("index is not in strictly ascending plugin order");
  return Object.freeze({ schema: record.schema, generationId: record.generationId, modules: Object.freeze(modules) });
}

