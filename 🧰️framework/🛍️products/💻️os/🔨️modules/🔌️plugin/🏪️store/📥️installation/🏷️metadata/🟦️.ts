import { lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_MAX_BYTES, parseComponentReceiptV1 } from "../../../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../../../📇️registry/✅️catalog-verification/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import extensionSnapshotSchema from "../../../../../../../🔨️modules/🎠️kernel/🔌️plugin-source/🧬️schema/📦️extension-snapshot.json" with { type: "json" };
import type { ExtensionPackageDependency, InstalledExtensionRecord } from "../🟦️.ts";

const EXTENSION_DESCRIPTOR_FILE = "🔣️.json";
const EXTENSION_DESCRIPTOR_PACK = "🛂️.descriptor.semio";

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

