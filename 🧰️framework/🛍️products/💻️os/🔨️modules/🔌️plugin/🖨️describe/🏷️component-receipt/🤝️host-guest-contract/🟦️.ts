/** 🤝️ The one host-guest contract identity both the browser activation and the native `--serve-existing` route judge a guest by.
 * @see ./🧬️schema/🔣️.json */
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { cargoProvenanceRowsDigestV1, orderedCargoProvenanceRowsV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { noticeLanguagesV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

const CONTRACT = schema.$defs.HostGuestContractV1.const;
const CONTRACT_PATH = new RegExp(CONTRACT.contractPathPattern, "u");
const IDENTITY = schema.$defs.HostGuestContractIdentityV1.const;
const DIGEST = new RegExp(schema.$defs.HostGuestContractIdentityRecordV1.properties.digest.pattern, "u");

/** 🪪️ The file name a host or guest artifact carries its contract identity record under. */
export const HOST_GUEST_CONTRACT_RECORD_FILE = IDENTITY.recordFile;
export const HOST_GUEST_CONTRACT_RECORD_MAX_BYTES = IDENTITY.maximumRecordBytes;

/** 🪪️ The contract identity record published beside a host or guest artifact. */
export type HostGuestContractIdentityV1 = Readonly<{ schema: string; digest: string }>;

/** 🔢️ The most contract paths a verdict names. */
export const HOST_GUEST_CONTRACT_MAXIMUM_SUBJECTS = CONTRACT.maximumSubjects;

/** 🤝️ Whether `path` is a source of the host-guest contract a host and a component guest both compile. */
export function isHostGuestContractPathV1(path: string): boolean {
  return CONTRACT.contractRoots.some(root => path.startsWith(root)) && CONTRACT_PATH.test(path);
}

/** 🔀️ The sorted contract paths among `paths`, capped at {@link HOST_GUEST_CONTRACT_MAXIMUM_SUBJECTS}, with the uncapped count. */
export function hostGuestContractSubjectsV1(paths: Iterable<string>): Readonly<{ count: number; paths: readonly string[] }> {
  const contract = [...paths].filter(isHostGuestContractPathV1).sort();
  return Object.freeze({ count: contract.length, paths: Object.freeze(contract.slice(0, HOST_GUEST_CONTRACT_MAXIMUM_SUBJECTS)) });
}

/** 🗣️ The incompatibility text in one language. */
export function hostGuestContractTextV1(count: number, firstPath: string, language: "en" | "de"): string {
  return CONTRACT.messages.incompatible[language].replace("{contractChangedCount}", String(count)).replace("{path}", firstPath);
}

/** 🗣️ The incompatibility text in every language the language protocol chooses (both when it chooses none), joined by ` | `. */
export function hostGuestContractNoticeV1(count: number, firstPath: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  return noticeLanguagesV1(CONTRACT.languages as ("en" | "de")[], environment).map(language => hostGuestContractTextV1(count, firstPath, language)).join(" | ");
}

/** 🔁️ The rebuild-required text for one served-under-`serve` component in one language. */
export function hostGuestRebuildTextV1(pluginId: string, firstPath: string, language: "en" | "de"): string {
  return CONTRACT.messages.rebuildRequired[language].replace("{pluginId}", pluginId).replace("{path}", firstPath);
}

/** 🔁️ The rebuild-required text in every language the language protocol chooses (both when it chooses none), joined by ` | `. */
export function hostGuestRebuildNoticeV1(pluginId: string, firstPath: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  return noticeLanguagesV1(CONTRACT.languages as ("en" | "de")[], environment).map(language => hostGuestRebuildTextV1(pluginId, firstPath, language)).join(" | ");
}

/** 📜️ One contract source: its repository-relative path and the SHA-256 of its bytes. */
export type HostGuestContractRowV1 = readonly [string, string];

/** 📜️ The contract sources below `repoRoot` with their content digests, ordered by their NUL-joined UTF-8 bytes on every filesystem, read cancellably.
 * @see ./🧬️schema/🔣️.json — `HostGuestContractV1` */
export async function hostGuestContractRowsV1(repoRoot: string, signal?: AbortSignal): Promise<readonly HostGuestContractRowV1[]> {
  const rows: HostGuestContractRowV1[] = [];
  const walk = async (path: string): Promise<void> => {
    signal?.throwIfAborted();
    for (const entry of await readdir(join(repoRoot, path), { withFileTypes: true })) {
      const child = path + entry.name;
      if (entry.isDirectory()) await walk(child + "/");
      else if (entry.isFile() && CONTRACT_PATH.test(child)) rows.push([child, createHash("sha256").update(await readFile(join(repoRoot, child))).digest("hex")]);
    }
  };
  for (const root of CONTRACT.contractRoots) await walk(root);
  if (!rows.length) throw new Error("host-guest contract sources are absent");
  return Object.freeze(orderedCargoProvenanceRowsV1(rows).rows.map(row => Object.freeze(row) as HostGuestContractRowV1));
}

/** 🪪️ The contract identity of already-read contract rows.
 * @see ./🧬️schema/🔣️.json — `HostGuestContractIdentityV1` */
export function hostGuestContractRowsIdentityV1(rows: readonly HostGuestContractRowV1[]): HostGuestContractIdentityV1 {
  return Object.freeze({ schema: IDENTITY.schema, digest: cargoProvenanceRowsDigestV1(rows) });
}

/** 🪪️ Computes the contract identity of the sources below `repoRoot`: the one function every host and guest build records its identity with.
 * @see ./🧬️schema/🔣️.json — `HostGuestContractIdentityV1` */
export async function hostGuestContractIdentityV1(repoRoot: string, signal?: AbortSignal): Promise<HostGuestContractIdentityV1> {
  return hostGuestContractRowsIdentityV1(await hostGuestContractRowsV1(repoRoot, signal));
}

/** 🖋️ The one canonical record encoding: schema key order, one line, one trailing newline. */
export function encodeHostGuestContractIdentityV1(identity: HostGuestContractIdentityV1): string {
  return `${JSON.stringify({ schema: identity.schema, digest: identity.digest })}\n`;
}

/** 🔐️ Strict-decodes a record; `undefined` for anything not exactly canonical. */
export function parseHostGuestContractIdentityV1(text: string): HostGuestContractIdentityV1 | undefined {
  if (text.length > IDENTITY.maximumRecordBytes) return undefined;
  try {
    const value = JSON.parse(text) as Record<string, unknown>;
    if (value === null || typeof value !== "object" || value.schema !== IDENTITY.schema || typeof value.digest !== "string" || !DIGEST.test(value.digest)) return undefined;
    const identity = Object.freeze({ schema: IDENTITY.schema, digest: value.digest });
    return encodeHostGuestContractIdentityV1(identity) === text ? identity : undefined;
  } catch { return undefined; }
}

/** 📂️ Reads the identity record `directory` carries, `undefined` when absent or not canonical. */
export async function readHostGuestContractIdentityV1(directory: string): Promise<HostGuestContractIdentityV1 | undefined> {
  try { return parseHostGuestContractIdentityV1(await readFile(join(directory, HOST_GUEST_CONTRACT_RECORD_FILE), "utf8")); } catch { return undefined; }
}
