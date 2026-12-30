import { lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_MAX_BYTES, parseComponentReceiptV1 } from "../../../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../../../📇️registry/✅️catalog-verification/🟦️.ts";
import { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE } from "../../../📇️registry/📦️deployment/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { parseInstallationDirectoryV1 } from "../../../../../../../📦️packages/🟦️typescript/🪪️identity/📁️installation/🟦️.ts";
import { parseLocalizedLabelV1 } from "@semio-tech/framework-manifest/localized-labels";
import extensionSnapshotSchema from "../../../../../../../🔨️modules/🎠️kernel/🔌️plugin-source/🧬️schema/📦️extension-snapshot.json" with { type: "json" };
import type { ExtensionPackageDependency, InstalledExtensionRecord } from "../🟦️.ts";
import rosterSchema from "../🧬️schema/📇️roster/🔣️.json" with { type: "json" };

const EXTENSION_DESCRIPTOR_FILE = "🔣️.json";
const EXTENSION_DESCRIPTOR_PACK = "🛂️.descriptor.semio";
const installedFields = rosterSchema.properties.extensions.items.properties;
const installedHashPattern = new RegExp(installedFields.packageHash.pattern, "u");

/** 🧾️ Projects an installed extension from the descriptor pair and the deployment owner's identity. */
export function createInstalledExtensionRecordV1(input: {
  readonly jsonBytes: Uint8Array;
  readonly packBytes: Uint8Array;
  readonly pluginId: string;
  readonly packageId: string;
  readonly extendsHost: string | undefined;
  readonly directoryName: string;
  readonly packageHash: string;
  readonly installedAt: number;
}): InstalledExtensionRecord {
  const { jsonBytes, packBytes, pluginId, packageId, extendsHost, packageHash, installedAt } = input;
  const pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
  if (pair.role !== "extension" || pair.pluginId !== pluginId || pair.packageId !== packageId || !extendsHost || pair.extends !== extendsHost) {
    throw new Error(`${pluginId}: installed extension descriptor identity mismatch`);
  }
  if (pair.version.length < installedFields.version.minLength || !installedHashPattern.test(packageHash)
    || !Number.isSafeInteger(installedAt) || installedAt < installedFields.installedAt.minimum) {
    throw new Error(`${pluginId}: invalid extension installation evidence`);
  }
  const directoryName = parseInstallationDirectoryV1(input.directoryName);
  const manifest = pair.descriptor.manifest as { readonly label: unknown };
  const label = parseLocalizedLabelV1(manifest.label, `${pluginId}: manifest.label`);
  return {
    extensionId: pluginId, directoryName, version: pair.version, label, extends: extendsHost,
    moduleUrl: `${MODULE_EXTENSION_ROUTE}/${directoryName}/${MODULE_BRIDGE_FILE}`, packageHash, installedAt,
  };
}

/** 📌️ Admits the ordered exact dependency pins, with the extension host first. */
export function extensionPackageDependencies(value: unknown, extendsHost: string): ExtensionPackageDependency[] {
  if (!Array.isArray(value) || value.length === 0) throw new Error("Extension package requires dependency pins");
  const dependencies = value.map((dependency: unknown) => {
    const row = dependency as Partial<ExtensionPackageDependency> | null;
    if (!row || typeof row.pluginId !== "string" || !row.pluginId || typeof row.version !== "string" || !/^=\d+\.\d+\.\d+$/u.test(row.version)) {
      throw new Error("Extension package requires an exact dependency pin");
    }
    return { pluginId: row.pluginId, version: row.version };
  });
  if (dependencies[0]?.pluginId !== extendsHost || new Set(dependencies.map(dependency => dependency.pluginId)).size !== dependencies.length) {
    throw new Error("Extension package requires distinct dependencies and its declared host first");
  }
  return dependencies;
}

function readBoundedGenerationFile(path: string, maximum: number): Buffer {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat?.isFile() || stat.size === 0 || stat.size > maximum) throw new Error("Invalid extension generation evidence");
  return readFileSync(path);
}

/** 🏷️ Projects group metadata only from the immutable, receipt-bound descriptor generation. */
export function installedExtensionMetadata(directory: string, record: InstalledExtensionRecord): { readonly tags: readonly string[]; readonly dependencies: readonly ExtensionPackageDependency[] } {
  const json = readBoundedGenerationFile(join(directory, EXTENSION_DESCRIPTOR_FILE), CATALOG_DESCRIPTOR_MAX_BYTES);
  const pack = readBoundedGenerationFile(join(directory, EXTENSION_DESCRIPTOR_PACK), CATALOG_DESCRIPTOR_MAX_BYTES);
  const receipt = parseComponentReceiptV1(readBoundedGenerationFile(join(directory, COMPONENT_RECEIPT_FILE), COMPONENT_RECEIPT_MAX_BYTES).toString("utf8"));
  const pair = verifySemanticDescriptorPairBytesV1(json, pack);
  const manifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(json)).manifest as Record<string, unknown>;
  if (pair.role !== "extension" || pair.pluginId !== record.extensionId || pair.version !== record.version || pair.extends !== record.extends || receipt.pluginId !== pair.pluginId || receipt.packageId !== pair.packageId || receipt.semanticDescriptorSha256 !== pair.semanticSha256 || !isDeepStrictEqual(manifest.label, record.label)) throw new Error("Extension snapshot descriptor identity mismatch");
  const dependencies = extensionPackageDependencies(manifest.dependencies, record.extends);
  const tags = manifest.tags ?? [];
  const policy = extensionSnapshotSchema.properties.extensions.items.properties;
  if (!Array.isArray(tags) || tags.length > policy.tags.maxItems || tags.some(tag => typeof tag !== "string" || tag.length > policy.tags.items.maxLength || !new RegExp(policy.tags.items.pattern, "u").test(tag)) || new Set(tags).size !== tags.length || dependencies.length > policy.dependencies.maxItems || dependencies.some(dependency => dependency.pluginId.length > policy.dependencies.items.properties.pluginId.maxLength || dependency.version.length > policy.dependencies.items.properties.version.maxLength)) throw new Error("Extension snapshot metadata exceeds its bounds");
  return { tags, dependencies };
}

