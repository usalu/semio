import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import codecOwnerSchema from "./🧬️schema/codec-owner.json" with { type: "json" };
import creationTargetSchema from "./🧬️schema/creation-target.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { lstatSync, readFileSync, realpathSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";

export type FactoryShardV1 = Readonly<{ package: string; manifest: string; component: string; apps: readonly string[] }>;
export type FactoryCreationTargetV1 = Readonly<{appId:string;artifactKind:string;artifactSchema:string}>;
function canonicalManifest(path: string): boolean { return !/[\\:\x00-\x1f]/u.test(path) && !path.startsWith("/") && !path.split("/").some(part => !part || part === "." || part === "..") && path.endsWith("/Cargo.toml"); }

/** 🧩️ Admits an exact authored factory roster without changing plugin discovery. */
export function parseFactoryShardRosterV1(value: unknown): readonly FactoryShardV1[] {
  const errors = validateJsonSchemaSubset(schema, value);
  if (errors.length) throw Error(`Invalid factory shard roster: ${errors.join("; ")}`);
  const rows = value as FactoryShardV1[], seen = new Set<string>();
  for (const row of rows) {
    if (!canonicalManifest(row.manifest)) throw Error("Canonical repository-relative Cargo manifest required");
    for (const [kind, values] of [["package", [row.package]], ["manifest", [row.manifest]], ["component", [row.component]], ["app", row.apps]] as const) for (const item of values) {
      const key = `${kind}:${item}`;
      if (seen.has(key)) throw Error(`Duplicate factory shard ${kind}: ${item}`);
      seen.add(key);
    }
  }
  return Object.freeze(rows.map(row => Object.freeze({ ...row, apps: Object.freeze([...row.apps]) })));
}

function factoryManifestMetadataV1(manifest: object): Record<string, unknown> | undefined {
  return (manifest as { package?: { metadata?: { semio?: Record<string, unknown> } } }).package?.metadata?.semio;
}

/** 📖️ Reads optional authored shard facts from a decoded Cargo manifest. */
export function readFactoryShardRosterV1(manifest: unknown): readonly FactoryShardV1[] | undefined {
  if (!manifest || typeof manifest !== "object") throw Error("Cargo manifest object required");
  const value = factoryManifestMetadataV1(manifest)?.["factory-shards"];
  return value === undefined ? undefined : parseFactoryShardRosterV1(value);
}

/** 🔐️ Reads the exact release factory roster and its explicitly authored codec authority. */
export function readReleaseFactoryShardRosterV1(manifest: unknown): Readonly<{ shards: readonly FactoryShardV1[]; codecOwner: string; creationTarget?:FactoryCreationTargetV1 }> | undefined {
  const shards = readFactoryShardRosterV1(manifest);
  const metadata=factoryManifestMetadataV1(manifest as object),codecOwner=metadata?.["factory-codec-owner"],creation=metadata?.["factory-creation-target"];
  if (!shards && codecOwner === undefined && creation === undefined) return undefined;
  if (!shards || typeof codecOwner !== "string" || validateJsonSchemaSubset(codecOwnerSchema, codecOwner).length || !shards.some(row => row.component === codecOwner)) throw Error("Release factory codec owner must be an authored member");
  if(creation===undefined)return Object.freeze({shards,codecOwner});
  if(validateJsonSchemaSubset(creationTargetSchema,creation).length)throw Error("Closed factory creation target required");
  const target=creation as {app:string;artifact:string;schema:string};
  if([target.app,target.artifact,target.schema].some(value=>/[\u0000-\u001f\u007f]/u.test(value))||!target.app.endsWith("#editor")||!shards.some(row=>row.apps.includes(target.app)))throw Error("Factory creation target must name an authored editor");
  return Object.freeze({shards,codecOwner,creationTarget:Object.freeze({appId:target.app,artifactKind:target.artifact,artifactSchema:target.schema})});
}

/** 📄️ Reads one bounded physical manifest from the exact canonical root. */
export function readPhysicalCargoManifestV1(root: string, manifest: string, decode: (text: string) => unknown): unknown {
  if (!isAbsolute(root) || resolve(root) !== root || realpathSync(root) !== root || !canonicalManifest(manifest)) throw Error("Physical canonical source and manifest required");
  const path = join(root, ...manifest.split("/")), before = lstatSync(path);
  if (!before.isFile() || before.isSymbolicLink() || before.size > 65536 || realpathSync(path) !== path) throw Error("Physical bounded shard manifest required");
  const text = readFileSync(path, "utf8"), after = lstatSync(path);
  if (before.dev !== after.dev || before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || before.ctimeMs !== after.ctimeMs) throw Error("Shard manifest changed while reading");
  return decode(text);
}

/** 🔐️ Binds roster paths and package names to physical manifests in the held source root. */
export async function verifyFactoryShardManifestsV1(root: string, rows: readonly FactoryShardV1[], decode: (text: string) => unknown): Promise<readonly unknown[]> {
  const manifests: unknown[] = [];
  for (const row of parseFactoryShardRosterV1(rows)) {
    const decoded = readPhysicalCargoManifestV1(root, row.manifest, decode) as { package?: { name?: unknown } };
    if (decoded?.package?.name !== row.package) throw Error("Shard Cargo package differs from roster");
    manifests.push(decoded);
  }
  return Object.freeze(manifests);
}
