import { lstatSync } from "node:fs";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { fileDigest } from "../../📦️distribution/📋️inventory/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type BrowserReceiptIdentityV1 = Readonly<{
  owner: string;
  plugin: string;
  package: string;
  profile: "prototype" | "release";
  sourceTreeDigest: string;
  provenanceSha256: string;
  sourceCutDigest: string | null;
}>;
export type BrowserReceiptV1 = Readonly<{
  version: 1;
  identity: BrowserReceiptIdentityV1;
  files: readonly Readonly<{ path: string; bytes: number; sha256: string }>[];
}>;

/** 🧾️ Captures the exact bounded browser artifact roster and its producer identity. */
export async function captureBrowserReceiptV1(files: ReadonlyMap<string, string>, identity: BrowserReceiptIdentityV1, signal?: AbortSignal): Promise<BrowserReceiptV1> {
  signal?.throwIfAborted();
  const rows = [];
  for (const [path, file] of [...files].sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)))) {
    signal?.throwIfAborted();
    if (!path || path.startsWith("/") || path.includes("\\") || path.includes(":") || path.split("/").some(part => !part || part === "." || part === "..")) {
      throw Error("Canonical browser receipt path required");
    }
    const before = lstatSync(file);
    if (!before.isFile() || before.isSymbolicLink() || before.nlink !== 1) throw Error("Physical browser artifact required");
    const sha256 = await fileDigest(file, signal), after = lstatSync(file);
    if (before.dev !== after.dev || before.ino !== after.ino || before.size !== after.size || before.mtimeMs !== after.mtimeMs || before.ctimeMs !== after.ctimeMs) {
      throw Error("Browser artifact changed while hashing");
    }
    rows.push({ path, bytes: before.size, sha256 });
  }
  signal?.throwIfAborted();
  const value = { version: 1 as const, identity: { ...identity }, files: rows };
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Closed browser artifact receipt required");
  return value;
}

/** ✅️ Verifies the complete observed roster and identity against a closed byte receipt. */
export async function verifyBrowserReceiptV1(files: ReadonlyMap<string, string>, receipt: unknown, identity: BrowserReceiptIdentityV1, signal?: AbortSignal): Promise<boolean> {
  signal?.throwIfAborted();
  if (validateJsonSchemaSubset(schema, receipt).length) return false;
  try {
    const actual = await captureBrowserReceiptV1(files, identity, signal), expected = receipt as BrowserReceiptV1;
    return (Object.keys(actual.identity) as (keyof BrowserReceiptIdentityV1)[]).every(key => actual.identity[key] === expected.identity[key])
      && actual.files.length === expected.files.length
      && actual.files.every((row, index) => row.path === expected.files[index]?.path && row.bytes === expected.files[index]?.bytes && row.sha256 === expected.files[index]?.sha256);
  } catch (error) {
    signal?.throwIfAborted();
    return false;
  }
}


/** 🔐️ Compares a receipt with file facts from a retained artifact inspection. */
export function verifyInspectedBrowserReceiptV1(files: readonly string[], digests: Readonly<Record<string, string>> | undefined, sizes: Readonly<Record<string, number>> | undefined, receipt: unknown, identity: BrowserReceiptIdentityV1, signal?: AbortSignal): boolean {
  signal?.throwIfAborted();
  if (!digests || !sizes || validateJsonSchemaSubset(schema, receipt).length) return false;
  const expected = receipt as BrowserReceiptV1;
  const names = [...files].sort((a,b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const facts = (keys: string[]) => keys.filter(key => key !== ".semio-artifact.json").sort((a,b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  if (new Set(names).size !== names.length || JSON.stringify(names) !== JSON.stringify(facts(Object.keys(digests))) || JSON.stringify(names) !== JSON.stringify(facts(Object.keys(sizes)))) return false;
  if (!(Object.keys(identity) as (keyof BrowserReceiptIdentityV1)[]).every(key => identity[key] === expected.identity[key]) || expected.files.length !== names.length) return false;
  return expected.files.every((row,index) => row.path === names[index] && row.bytes === sizes[row.path] && row.sha256 === digests[row.path]);
}
