import { createHash } from "node:crypto";
import { readFileSync, readdirSync, realpathSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { withArtifactRelativeDirectoryV1, type ArtifactRelativeDirectoryV1 } from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import { compileJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { machinePathV1 } from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟨️.mjs";
import data from "./🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { refuseRegistryV1 } from "../../📖️texts/🟦️.ts";
import { inspectDependencyTreeV1 } from "../../../../🏗️build/🚪️door/🧯️dependency-heal/🟨️.mjs";

/** 🧷️ The closed contract of the sealed dependency stamp, validated once against its schema. */
export const dependencyStampContractV1 = (() => { const errors = compileJsonSchemaSubset(schema, schema).validate(data); if (errors.length > 0) throw refuseRegistryV1("invalid","provision.dependency-stamp-contract-invalid",{},{ cause: errors.slice(0, 4) }); return data; })();

/** 🔩️ Everything the stamp key is derived from, in the order the key text lists it. */
export type DependencyStampPartsV1 = Readonly<{ lock: string; inputs: readonly Readonly<{ path: string; sha256: string }>[]; manifests: readonly Readonly<{ path: string; sha256: string }>[]; store: Readonly<{ path: string; identity: string }>; generation: string; receipts: readonly string[] }>;

const sha256 = (bytes: Uint8Array | string): string => createHash("sha256").update(bytes).digest("hex");
const bytewise = (left: string, right: string): number => Buffer.compare(Buffer.from(left), Buffer.from(right));

/** 🔑️ Derives the key of the sources alone (lock, inputs, manifests, store) as the lowercase SHA-256 of the line text the schema declares. */
export function dependencyStampSourceKeyV1(parts: DependencyStampPartsV1): string {
  const lines = [`protocol\t${dependencyStampContractV1.protocol}`, `lock\t${parts.lock}`, ...[...parts.inputs].sort((a, b) => bytewise(a.path, b.path)).map((row) => `input\t${row.path}\t${row.sha256}`), ...[...parts.manifests].sort((a, b) => bytewise(a.path, b.path)).map((row) => `manifest\t${row.path}\t${row.sha256}`), `store\t${parts.store.path}\t${parts.store.identity}`];
  return sha256(`${lines.join("\n")}\n`);
}

/** 🔑️ Derives the full stamp key: the source lines followed by the identity of the generation directory and the names of its content-addressed receipts. */
export function dependencyStampKeyV1(parts: DependencyStampPartsV1): string {
  const lines = [`protocol\t${dependencyStampContractV1.protocol}`, `lock\t${parts.lock}`, ...[...parts.inputs].sort((a, b) => bytewise(a.path, b.path)).map((row) => `input\t${row.path}\t${row.sha256}`), ...[...parts.manifests].sort((a, b) => bytewise(a.path, b.path)).map((row) => `manifest\t${row.path}\t${row.sha256}`), `store\t${parts.store.path}\t${parts.store.identity}`, `generation\t${parts.generation}`, ...[...parts.receipts].sort(bytewise).map((name) => `receipt\t${name}`)];
  return sha256(`${lines.join("\n")}\n`);
}

const identity = (path: string): string => { const facts = statSync(path, { bigint: true }); return `${facts.dev}:${facts.ino}`; };
const digestOf = (path: string): string | undefined => { try { return sha256(readFileSync(path)); } catch { return undefined; } };

/** 👁️ Observes the parts of one workspace in O(manifests) reads and returns nothing when any part cannot be vouched for or the installed tree is damaged (the stamp is never trusted alone), so the complete verification decides instead. */
export function observeDependencyStampV1(root: string): DependencyStampPartsV1 | undefined {
  try {
    const base = resolve(root), contract = dependencyStampContractV1;
    if (inspectDependencyTreeV1(base).status === "damaged") return undefined;
    const lock = digestOf(join(base, contract.lockFile)), rootManifest = readFileSync(join(base, contract.manifestFile), "utf8"), parsed = JSON.parse(rootManifest) as { workspaces?: unknown; patchedDependencies?: Record<string, string> };
    if (lock === undefined || !Array.isArray(parsed.workspaces) || parsed.workspaces.some((entry) => typeof entry !== "string" || /[*?{}[\]!]/u.test(entry))) return undefined;
    const manifests = [contract.manifestFile, ...(parsed.workspaces as string[]).map((entry) => `${entry}/${contract.manifestFile}`)].map((path) => ({ path, sha256: digestOf(join(base, path)) }));
    if (manifests.some((row) => row.sha256 === undefined)) return undefined;
    const patches = Object.values(parsed.patchedDependencies ?? {}).map((path) => ({ path, sha256: digestOf(join(base, path)) })), extras = contract.extraInputs.map((path) => ({ path, sha256: digestOf(join(base, path)) ?? "absent" }));
    if (patches.some((row) => row.sha256 === undefined)) return undefined;
    const store = realpathSync(join(base, "node_modules")), generation = machinePathV1(base, ...contract.generationDirectory);
    return { lock, inputs: [...extras, ...(patches as { path: string; sha256: string }[])], manifests: manifests as { path: string; sha256: string }[], store: { path: store, identity: identity(store) }, generation: identity(generation), receipts: readdirSync(generation).filter((name) => name.endsWith(contract.receiptSuffix)) };
  } catch { return undefined; }
}

/** 🗝️ The current full and source keys of one workspace, or nothing when they cannot be derived. */
export function currentDependencyStampV1(root: string): Readonly<{ key: string; source: string }> | undefined {
  const parts = observeDependencyStampV1(root);
  return parts === undefined ? undefined : { key: dependencyStampKeyV1(parts), source: dependencyStampSourceKeyV1(parts) };
}

const stampLocation = (root: string, file: readonly string[]): readonly [string, string] => {
  if (![dependencyStampContractV1.file, dependencyStampContractV1.storeFile].some((value) => JSON.stringify(value) === JSON.stringify(file))) throw refuseRegistryV1("invalid","provision.declared-dependency-stamp-required");
  return [join(resolve(root), ...file.slice(0, -1)), file[file.length - 1]!];
};
const withStampControl = <T>(root: string, body: (directory: ArtifactRelativeDirectoryV1) => Promise<T>): Promise<T> =>
  withArtifactRelativeDirectoryV1(resolve(root), () => {}, (workspace) => workspace.withDirectory(".cache", (cache) => cache.withDirectory("b", (build) => build.withDirectory("c", body))));

/** 📖️ Reads the sealed key of one workspace, or nothing when no valid stamp exists. */
export async function readDependencyStampV1(root: string, file: readonly string[] = dependencyStampContractV1.file): Promise<string | undefined> {
  try {
    const [, name] = stampLocation(root, file);
    const row = await withStampControl(root, async (parent) => {
      const entry = await parent.entry(name);
      if (!entry || entry.kind !== "file" || entry.nlink !== 1n || entry.size > 1024n) return undefined;
      return parent.withFile(name, async (handle) => { const bytes = Buffer.alloc(Number(entry.size)); if (handle.read(bytes, 0, bytes.length, 0) !== bytes.length) throw refuseRegistryV1("invalid","provision.complete-dependency-stamp-required"); return JSON.parse(bytes.toString("utf8")) as { protocol?: unknown; key?: unknown }; });
    });
    if (!row) return undefined;
    return row.protocol === dependencyStampContractV1.protocol && typeof row.key === "string" && /^[0-9a-f]{64}$/u.test(row.key) ? row.key : undefined;
  } catch { return undefined; }
}

/** 🔏️ Publishes one bounded stamp under the checkout's owned control directory. */
export async function sealDependencyStampV1(root: string, key: string, file: readonly string[] = dependencyStampContractV1.file): Promise<void> {
  if (!/^[0-9a-f]{64}$/u.test(key)) throw refuseRegistryV1("invalid","provision.valid-dependency-stamp-key-required");
  const [directory, name] = stampLocation(root, file);
  await withStampControl(root, async (anchor) => {
    const identity = anchor.stat();
    await withArtifactRelativeDirectoryV1(directory, () => {}, async (parent) => {
      const actual = parent.stat();
      if (identity.dev !== actual.dev || identity.ino !== actual.ino || identity.mode !== actual.mode) throw refuseRegistryV1("invalid","provision.anchored-dependency-control-directory-required");
      const expected = await parent.captureFilePublication(name, 1024);
      await parent.publishFile(expected, Buffer.from(`${JSON.stringify({ protocol: dependencyStampContractV1.protocol, key })}\n`));
    });
  });
}

/** 🧹️ Whether the environment asks for the complete verification instead of the stamp. */
export const dependencyStampBypassedV1 = (environment: Readonly<Record<string, string | undefined>>): boolean => environment[dependencyStampContractV1.verifyVariable] === "full";

/** 💬️ The stamp message in one declared language. */
export const dependencyStampMessageV1 = (language: string, command: string): string => (dependencyStampContractV1.messages.stamped as Record<string, string>)[language]!.replaceAll("{command}", command);
