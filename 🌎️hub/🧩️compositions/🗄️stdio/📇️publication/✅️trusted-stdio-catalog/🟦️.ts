import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { SHIPPED_COMPONENT_MAX_BYTES, SHIPPED_COMPONENT_PROFILE, componentDeliverableV1 } from "@semio-tech/framework-plugin/describe/component-receipt";

const CATALOG_ARTIFACT_MAX_BYTES = SHIPPED_COMPONENT_MAX_BYTES;

export type TrustedStdioNativeCodecV1 = {
  readonly artifactKind: string;
  readonly artifactSchema: string;
  readonly packSchemaHash: string;
  readonly protocolSourceSha256: string;
  readonly factoryId: string;
  readonly extension: string;
};


export type TrustedStdioNativeCodecReceiptV1 = TrustedStdioNativeCodecV1 & {
  readonly protocolPath: string;
  readonly artifactDefinitionPath: string;
};


export type TrustedStdioOpenTargetV1 = TrustedStdioNativeCodecV1 & {
  readonly role: "editor";
  readonly surfaceId: string;
};


export type TrustedStdioComponentAdmissionV1 = {
  readonly status: "admitted" | "exceeds-limit" | "absent";
  readonly limitBytes: number;
  readonly byteLength?: number;
  readonly path?: string;
};


export type TrustedStdioCatalogV1 = {
  readonly schemaVersion: 1;
  readonly pluginId: string;
  readonly packageId: string;
  readonly version: string;
  readonly nativeCodecs: readonly TrustedStdioNativeCodecV1[];
  readonly openTargets: readonly TrustedStdioOpenTargetV1[];
  readonly publication: "committed" | "withheld" | "failed";
  readonly hubBundle: "withheld";
  readonly componentAdmission: TrustedStdioComponentAdmissionV1;
};


export type TrustedStdioCatalogPublicationV1 = {
  readonly publication: TrustedStdioCatalogV1["publication"];
  readonly catalog: TrustedStdioCatalogV1;
  readonly catalogSha256: string;
  readonly outPath: string;
};


export const TRUSTED_STDIO_FACTORY_SCHEMA = "semio.stdio.native-openable-catalog-provider/v1";

export const TRUSTED_STDIO_VERSION = "0.1.0";

export const TRUSTED_STDIO_CATALOG_FILENAME = "trusted-stdio-catalog.json";

export type TrustedStdioOwnerV1 = string;

function ownerSuffix(owner: string): string {
  if (owner === "stdio") return "";
  if (!/^stdio-[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(owner)) throw new Error("Invalid stdio native owner");
  return `-${owner.slice("stdio-".length)}`;
}

function ownerComponent(stdioRoot: string, owner: string): { componentRoot: string; componentName: string } {
  ownerSuffix(owner);
  const file = join(stdioRoot, "🧩️composition", "🔣️.json");
  const info = lstatSync(file);
  if (!info.isFile() || info.isSymbolicLink() || info.size > 1024 * 1024) throw new Error("Composition owners must be a bounded regular file");
  const roster = JSON.parse(readFileSync(file, "utf8")) as { schema?: unknown; owners?: readonly { id?: unknown; root?: unknown; main?: unknown }[] };
  const entries = Array.isArray(roster.owners) ? roster.owners.filter(row => row.id === owner) : [];
  const entry = entries[0];
  if (roster.schema !== "semio.stdio.composition-owners/v1" || entries.length !== 1 || typeof entry?.root !== "string" || typeof entry.main !== "boolean" || entry.root.split("/").some(part => !part || part === "." || part === "..") || entry.root.includes("\\") || !entry.root.endsWith("/🦀️.rs") || entry.main !== (owner === "stdio")) throw new Error("Invalid stdio component owner");
  return { componentRoot: entry.main ? "🧩️component/📦️packages/🦀️rust" : join(dirname(entry.root), "🧩️component/📦️packages/🦀️rust"), componentName: `semio-hub-${owner}-component` };
}


/** 🗄️ Resolves this concrete publication owner's source root in the selected workspace. */
export function stdioOwnerRoot(repoRoot: string): string {
  return resolve(repoRoot, relative(findWorkspaceRoot(), resolve(import.meta.dirname, "../..")));
}

/** 🗄️ Locates the authored native-codec projection at the concrete Stdio composition owner. */
export function stdioNativeCodecFactoriesPath(stdioRoot: string, owner: TrustedStdioOwnerV1 = "stdio"): string {
  const catalogDir = join(stdioRoot, "🔌️plugin", "📇️catalog");
  return join(catalogDir, `📜️native-codec-factories${ownerSuffix(owner)}.json`);
}


/** 🗄️ Reads first-party stdio native codec receipts without trusting generated catalog files. */
export function loadFirstPartyStdioNativeCodecReceipts(repoRoot = findWorkspaceRoot(), owner: TrustedStdioOwnerV1 = "stdio"): TrustedStdioNativeCodecReceiptV1[] {
  const stdioRoot = stdioOwnerRoot(repoRoot);
  const factoriesPath = stdioNativeCodecFactoriesPath(stdioRoot, owner);
  const factoryInfo = lstatSync(factoriesPath);
  if (!factoryInfo.isFile() || factoryInfo.isSymbolicLink() || factoryInfo.size > 64 * 1024) throw new Error("stdio native codec receipts must be a bounded regular non-symlink file");
  const document = JSON.parse(readFileSync(factoriesPath, "utf8")) as {
    readonly schema?: unknown;
    readonly provider_id?: unknown;
    readonly plugin_id?: unknown;
    readonly package_id?: unknown;
    readonly receipts?: readonly Record<string, unknown>[];
  };
  if (document.schema !== TRUSTED_STDIO_FACTORY_SCHEMA || document.provider_id !== `${owner}/native-codecs/v1` || document.plugin_id !== owner || document.package_id !== `semio:${owner}`) {
    throw new Error("native-codec-factories.json identity is not its declared first-party owner");
  }
  if (!Array.isArray(document.receipts)) throw new Error("empty native codec catalog");
  const receipts: TrustedStdioNativeCodecReceiptV1[] = [];
  const receiptFields = ["artifact", "factory_id", "descriptor_codec_id", "runtime_capability_id", "artifact_kind", "artifact_schema", "extension", "pack_schema_hash", "protocol_source_sha256", "protocol_path", "definition_path"].sort();
  for (const row of document.receipts) {
    if (!row || Array.isArray(row) || JSON.stringify(Object.keys(row).sort()) !== JSON.stringify(receiptFields)) throw new Error("stdio native codec receipt fields are not closed");
    if (typeof row.artifact_kind !== "string" || typeof row.artifact_schema !== "string" || typeof row.pack_schema_hash !== "string" || typeof row.factory_id !== "string" || typeof row.extension !== "string" || typeof row.protocol_path !== "string" || typeof row.protocol_source_sha256 !== "string" || typeof row.definition_path !== "string") {
      throw new Error("stdio native codec receipt is incomplete");
    }
    if (!/^✏️s\/🔌️plugins\/🗄️stdio\/🗿️artifacts\/[^/]+\/📜️artifact-definition\.json$/u.test(row.definition_path) || !row.protocol_path.startsWith(`${row.definition_path.slice(0, row.definition_path.lastIndexOf("/"))}/`) || !row.protocol_path.endsWith("/📡️.protocol.semio") || row.protocol_path.split("/").some((segment: string) => segment === "." || segment === "..")) throw new Error("stdio native codec receipt source ownership is invalid");
    receipts.push({
      artifactKind: row.artifact_kind,
      artifactSchema: row.artifact_schema,
      packSchemaHash: row.pack_schema_hash,
      protocolSourceSha256: row.protocol_source_sha256,
      factoryId: row.factory_id,
      extension: row.extension,
      protocolPath: resolve(repoRoot, row.protocol_path),
      artifactDefinitionPath: resolve(repoRoot, row.definition_path),
    });
  }
  return receipts;
}


/** 🗄️ Admits only first-party stdio native codec receipts with separate declared pack identities and independently verified protocol source SHA-256. */
export function verifyStdioNativeCodecReceipts(receipts: readonly TrustedStdioNativeCodecReceiptV1[]): TrustedStdioNativeCodecV1[] {
  if (receipts.length > 1024) throw new Error("native codec catalog exceeds its bound");
  const seen = new Set<string>();
  const schemas = new Set<string>();
  const codecs: TrustedStdioNativeCodecV1[] = [];
  for (const row of receipts) {
    if (!/^[0-9a-f]{64}$/.test(row.packSchemaHash) || row.packSchemaHash === "0".repeat(64)) throw new Error(`${row.artifactKind}: pack schema digest is missing`);
    if (seen.has(row.factoryId)) throw new Error(`${row.artifactKind}: duplicate native codec`);
    seen.add(row.factoryId);
    const schema = JSON.stringify([row.artifactKind, row.artifactSchema]);
    if (schemas.has(schema)) throw new Error(`${row.artifactKind}: duplicate native codec schema`);
    schemas.add(schema);
    if (!existsSync(row.protocolPath)) throw new Error(`${row.artifactKind}: protocol file is missing`);
    const info = lstatSync(row.protocolPath);
    if (info.isSymbolicLink() || !info.isFile() || info.size > 1024 * 1024) throw new Error(`${row.artifactKind}: protocol must be a regular non-symlink file`);
    const digest = createHash("sha256").update(readFileSync(row.protocolPath)).digest("hex");
    if (digest !== row.protocolSourceSha256) throw new Error(`${row.artifactKind}: protocol source digest mismatch`);
    if (!existsSync(row.artifactDefinitionPath)) throw new Error(`${row.artifactKind}: artifact definition file is missing`);
    const definitionInfo = lstatSync(row.artifactDefinitionPath);
    if (definitionInfo.isSymbolicLink() || !definitionInfo.isFile() || definitionInfo.size > 1024 * 1024) throw new Error(`${row.artifactKind}: artifact definition must be a bounded regular non-symlink file`);
    const definition = JSON.parse(readFileSync(row.artifactDefinitionPath, "utf8")) as { readonly id?: unknown; readonly codecs?: readonly { readonly native_factory?: Record<string, unknown> }[] };
    const factories = definition.codecs?.filter((codec) => codec.native_factory?.factory_id === row.factoryId) ?? [];
    const factory = factories[0]?.native_factory;
    if (definition.id !== row.artifactKind || factories.length !== 1 || factory?.artifact_kind !== row.artifactKind || factory?.artifact_schema !== row.artifactSchema || factory?.extension !== row.extension || factory?.pack_schema_hash !== row.packSchemaHash) throw new Error(`${row.artifactKind}: pack schema identity mismatch`);
    codecs.push({ artifactKind: row.artifactKind, artifactSchema: row.artifactSchema, packSchemaHash: row.packSchemaHash, protocolSourceSha256: row.protocolSourceSha256, factoryId: row.factoryId, extension: row.extension });
  }
  codecs.sort((left, right) => { const a = [left.artifactKind, left.artifactSchema, left.factoryId].join("\0"), b = [right.artifactKind, right.artifactSchema, right.factoryId].join("\0"); return a < b ? -1 : a > b ? 1 : 0; });
  return codecs;
}


/** 🗄️ Reports whether a stdio component can be admitted under the shipped-component trusted-catalog bound. */
export function stdioComponentAdmission(repoRoot: string, owner: TrustedStdioOwnerV1 = "stdio"): TrustedStdioComponentAdmissionV1 {
  const limitBytes = CATALOG_ARTIFACT_MAX_BYTES;
  const candidates: string[] = [];
  const config = ownerComponent(stdioOwnerRoot(repoRoot), owner);
  const publication = componentDeliverableV1(join(stdioOwnerRoot(repoRoot), config.componentRoot), config.componentName, SHIPPED_COMPONENT_PROFILE).wasm;
  if (existsSync(publication)) candidates.push(publication);
  const development = resolve(repoRoot, "🧰️framework", "🛍️products", "💻️os", "🔨️modules", "🧑‍💻dev");
  if (existsSync(development)) {
    const modules = readdirSync(development).find((name) => name.includes("plugin-modules"));
    if (modules) {
      const stdioDir = readdirSync(join(development, modules)).find((name) => name === owner || name.endsWith(`️${owner}`));
      if (stdioDir) {
        for (const name of readdirSync(join(development, modules, stdioDir))) {
          if (name.endsWith(".wasm")) candidates.push(join(development, modules, stdioDir, name));
        }
      }
    }
  }
  if (candidates.length === 0) return { status: "absent", limitBytes };
  const chosen = candidates.map((path) => ({ path, byteLength: lstatSync(path).size })).sort((left, right) => right.byteLength - left.byteLength)[0]!;
  const path = relative(repoRoot, chosen.path).replaceAll("\\", "/");
  if (chosen.byteLength > limitBytes) return { status: "exceeds-limit", limitBytes, byteLength: chosen.byteLength, path };
  return { status: "admitted", limitBytes, byteLength: chosen.byteLength, path };
}


/** 🧩️ The exact selected codec and open-target contributions for this composition. */
export type TrustedStdioInventoryV1 = { readonly receipts: readonly TrustedStdioNativeCodecReceiptV1[]; readonly openTargets: readonly TrustedStdioOpenTargetV1[] };

/** 🏭️ Checks the source-authored owner of every projected native factory. */
export function validateStdioNativeCodecOwners(repoRoot: string, owner: TrustedStdioOwnerV1, receipts: readonly TrustedStdioNativeCodecReceiptV1[]): void {
  if (receipts.length > 1024) throw new Error("native codec catalog exceeds its bound");
  const artifacts = resolve(repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
  for (const receipt of receipts) {
    const definition = resolve(receipt.artifactDefinitionPath);
    const path = relative(artifacts, definition).replaceAll("\\", "/");
    if (!/^[^/]+\/📜️artifact-definition\.json$/u.test(path) || path.split("/").some(part => part === "." || part === "..")) throw new Error("native codec definition escapes its artifact owner");
    const composition = join(dirname(definition), "🧩️composition", "🔣️.json");
    const info = lstatSync(composition);
    if (!info.isFile() || info.isSymbolicLink() || info.size > 1024 * 1024) throw new Error("native codec composition must be a bounded regular file");
    const document = JSON.parse(readFileSync(composition, "utf8")) as { schema?: unknown; nativeFactories?: readonly { owner?: unknown; factoryId?: unknown }[] };
    const factories = document.nativeFactories?.filter(factory => factory.factoryId === receipt.factoryId) ?? [];
    if (document.schema !== "semio.stdio.composition-contribution/v1" || factories.length !== 1 || factories[0]!.owner !== owner) throw new Error(`native codec ${receipt.factoryId} is not authored for ${owner}`);
  }
}

/** 🛂️ Checks each contributed target against its admitted codec without choosing a default artifact. */
function admittedOpenTargets(codecs: readonly TrustedStdioNativeCodecV1[], targets: readonly TrustedStdioOpenTargetV1[]): TrustedStdioOpenTargetV1[] {
  if (!Array.isArray(targets) || targets.length > 1024) throw new Error("open target inventory exceeds its bound");
  const keys = ["artifactKind", "artifactSchema", "packSchemaHash", "protocolSourceSha256", "factoryId", "extension", "role", "surfaceId"].sort();
  const seen = new Set<string>();
  return targets.map(row => {
    if (!row || JSON.stringify(Object.keys(row).sort()) !== JSON.stringify(keys) || row.role !== "editor" || typeof row.surfaceId !== "string" || !/^[a-z0-9]+(?:[.-][a-z0-9]+)*$/u.test(row.surfaceId) || row.surfaceId.length > 256) throw new Error("open target contribution is invalid");
    const identity = [row.factoryId, row.role, row.surfaceId].join("\0");
    if (seen.has(identity)) throw new Error("duplicate open target contribution");
    seen.add(identity);
    const codec = codecs.find(codec => codec.factoryId === row.factoryId);
    if (!codec || Object.keys(codec).some(key => codec[key as keyof TrustedStdioNativeCodecV1] !== row[key as keyof TrustedStdioNativeCodecV1])) throw new Error("open target does not match its admitted codec");
    return { ...codec, role: row.role, surfaceId: row.surfaceId };
  });
}

/** 🗄️ Builds the exact selected catalog from owner-produced contributions. */
export function buildTrustedStdioCatalogV1(repoRoot = findWorkspaceRoot(), inventory?: TrustedStdioInventoryV1, owner: TrustedStdioOwnerV1 = "stdio"): TrustedStdioCatalogV1 {
  const receipts = inventory?.receipts ?? loadFirstPartyStdioNativeCodecReceipts(repoRoot, owner);
  validateStdioNativeCodecOwners(repoRoot, owner, receipts);
  const codecs = verifyStdioNativeCodecReceipts(receipts);
  let targets = inventory?.openTargets;
  if (!inventory) {
    const payloadPath = join(stdioOwnerRoot(repoRoot), "📇️publication", `📜️native-catalog${ownerSuffix(owner)}.json`);
    const info = lstatSync(payloadPath);
    if (!info.isFile() || info.isSymbolicLink() || info.size > 1024 * 1024) throw new Error("owned publication payload must be bounded and regular");
    const payload = JSON.parse(readFileSync(payloadPath, "utf8")) as TrustedStdioCatalogV1;
    if (payload.schemaVersion !== 1 || payload.pluginId !== owner || payload.packageId !== `semio:${owner}` || !Array.isArray(payload.nativeCodecs) || payload.nativeCodecs.length !== codecs.length || codecs.some((codec, index) => { const row = payload.nativeCodecs[index]; return !row || JSON.stringify(Object.keys(row).sort()) !== JSON.stringify(Object.keys(codec).sort()) || Object.keys(codec).some(key => codec[key as keyof TrustedStdioNativeCodecV1] !== row[key as keyof TrustedStdioNativeCodecV1]); })) throw new Error("owned publication payload codec inventory is stale");
    targets = payload.openTargets;
  }
  return {
    schemaVersion: 1,
    pluginId: owner,
    packageId: `semio:${owner}`,
    version: TRUSTED_STDIO_VERSION,
    nativeCodecs: codecs,
    openTargets: admittedOpenTargets(codecs, targets!),
    publication: "committed",
    hubBundle: "withheld",
    componentAdmission: stdioComponentAdmission(repoRoot, owner),
  };
}


/** 🗄️ Canonical catalog bytes hashed by the Node crypto publication oracle. */
export function encodeTrustedStdioCatalogV1(catalog: TrustedStdioCatalogV1): string {
  return `${JSON.stringify(catalog, null, 2)}\n`;
}


/** 🗄️ Writes a verified selected stdio catalog and returns the Node crypto receipt. */
export function publishTrustedStdioCatalogV1(options: { readonly outDir: string; readonly repoRoot?: string; readonly inventory?: TrustedStdioInventoryV1; readonly owner?: TrustedStdioOwnerV1 }): TrustedStdioCatalogPublicationV1 {
  const repoRoot = options.repoRoot ?? findWorkspaceRoot();
  const owner = options.owner ?? "stdio";
  const catalog = buildTrustedStdioCatalogV1(repoRoot, options.inventory, owner);
  const encoded = encodeTrustedStdioCatalogV1(catalog);
  mkdirSync(options.outDir, { recursive: true });
  const outPath = join(options.outDir, `trusted-stdio${ownerSuffix(owner)}-catalog.json`);
  writeFileSync(outPath, encoded);
  return { publication: catalog.publication, catalog, catalogSha256: createHash("sha256").update(encoded).digest("hex"), outPath };
}


