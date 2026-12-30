/** 🌳️ The sources a component build read, published beside its receipt, and the activation verdict that re-hashes them against the live tree.
 * @see ./🧬️schema/🔣️.json
 * @see ../🧬️schema/🔣️.json — `ComponentReceiptV1.sourceTreeDigest` */
import { createHash } from "node:crypto";
import { createReadStream, lstatSync, readFileSync } from "node:fs";
import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { orderedCargoProvenanceRowsV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { noticeLanguagesV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import { judgedSourceRootV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import { hostGuestContractSubjectsV1, isHostGuestContractPathV1 } from "../🤝️host-guest-contract/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_MAX_BYTES, parseComponentReceiptV1 } from "../🧬️schema/🟦️.ts";

/** 🗂️ The source list's file name beside the receipt in a plugin module. */
export const COMPONENT_SOURCES_FILE = "🧾️sources.json";

/** 🏷️ The schema tag every source list carries. */
export const COMPONENT_SOURCES_SCHEMA_ID = schema.$defs.ComponentSourcesV1.properties.schema.const;

/** 📏️ The most rows and changes the schema admits. */
const MAXIMUM_ROWS = schema.$defs.ComponentSourcesV1.properties.rows.maxItems;
const MAXIMUM_CHANGES = schema.$defs.ComponentSourceVerdictV1.oneOf[1]!.properties.changed!.maxItems!;
const SHA256 = new RegExp(schema.$defs.ComponentSha256.pattern, "u");
const PATH = new RegExp(schema.$defs.ComponentSourcePath.pattern, "u");
const MAXIMUM_PATH = schema.$defs.ComponentSourcePath.maxLength;
const TEXTS = schema.$defs.ComponentSourceTextsV1.const;

/** 📄️ One repository path and its digest, or null when the path was absent. */
export type ComponentSourceRowV1 = readonly [string, string | null];

/** 🌳️ One component's source list: its rows in digest order and the digest they hash to. */
export type ComponentSourcesV1 = Readonly<{ schema: string; sourceTreeDigest: string; rows: readonly ComponentSourceRowV1[] }>;

/** 🔀️ One recorded source or probe whose live observation differs. */
export type ComponentSourceChangeV1 = Readonly<{ path: string; recorded: string | null; live: string | null }>;

/** 🩺️ Activation's verdict on one staged module. */
export type ComponentSourceVerdictV1 =
  | Readonly<{ kind: "current" }>
  | Readonly<{ kind: "stale"; changedCount: number; changed: readonly ComponentSourceChangeV1[]; contractChangedCount: number; contractChanged: readonly string[] }>
  | Readonly<{ kind: "unattested"; reason: "receipt-missing" | "sources-missing" | "sources-unreadable" | "sources-unbound" }>;

function admitRow(row: unknown): ComponentSourceRowV1 {
  if (!Array.isArray(row) || row.length !== 2) throw new Error("component source row must be [path, sha256]");
  const [path, sha256] = row as unknown[];
  if (typeof path !== "string" || path.length > MAXIMUM_PATH || !PATH.test(path)) throw new Error(`component source path ${JSON.stringify(path)} is not repository-relative`);
  if (sha256 !== null && (typeof sha256 !== "string" || !SHA256.test(sha256))) throw new Error(`component source ${path} has no lowercase SHA-256`);
  return Object.freeze([path, sha256] as const);
}

/** 🌳️ Builds the source list of `rows` (any order, each path once), bound to the digest the receipt carries. */
export function componentSourcesV1(rows: Iterable<readonly [string, string | null]>): ComponentSourcesV1 {
  const input = [...rows].map(admitRow);
  if (input.length === 0 || input.length > MAXIMUM_ROWS) throw new Error(`component sources need 1 to ${MAXIMUM_ROWS} rows`);
  const { rows: admitted, digest } = orderedCargoProvenanceRowsV1(input);
  for (let index = 1; index < admitted.length; index++) if (admitted[index - 1]![0] === admitted[index]![0]) throw new Error(`component source ${admitted[index]![0]} is listed twice`);
  return Object.freeze({ schema: COMPONENT_SOURCES_SCHEMA_ID, sourceTreeDigest: digest, rows: Object.freeze(admitted) });
}

/** 🖋️ The one canonical encoding: schema key order, rows in digest order, one line, one trailing newline. */
export function encodeComponentSourcesV1(sources: ComponentSourcesV1): string {
  return `${JSON.stringify({ schema: sources.schema, sourceTreeDigest: sources.sourceTreeDigest, rows: sources.rows })}\n`;
}

/** 🔐️ Strict-decodes a source list: schema-valid, canonical, and its rows hash to its own digest. */
export function parseComponentSourcesV1(text: string): ComponentSourcesV1 {
  let value: unknown;
  try { value = JSON.parse(text); } catch (error) { throw new Error(`component sources are not JSON: ${(error as Error).message}`); }
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error("component sources are not a JSON object");
  const record = value as Record<string, unknown>;
  if (Object.keys(record).join(",") !== "schema,sourceTreeDigest,rows") throw new Error("component sources members must be exactly schema, sourceTreeDigest, rows");
  if (record.schema !== COMPONENT_SOURCES_SCHEMA_ID) throw new Error(`component sources schema must be ${COMPONENT_SOURCES_SCHEMA_ID}`);
  if (typeof record.sourceTreeDigest !== "string" || !SHA256.test(record.sourceTreeDigest)) throw new Error("component sources digest is not a lowercase SHA-256");
  if (!Array.isArray(record.rows)) throw new Error("component sources rows must be an array");
  const sources = componentSourcesV1(record.rows as [string, string | null][]);
  if (sources.sourceTreeDigest !== record.sourceTreeDigest) throw new Error("component source rows do not hash to their sourceTreeDigest");
  if (encodeComponentSourcesV1(sources) !== text) throw new Error("component sources are not in their canonical encoding");
  return sources;
}

/** ⚖️ The verdict on a module whose receipt names `receiptDigest`, given its source list and a reader of the live sha256 of a path (`null`: gone). */
export function componentSourceVerdictV1(receiptDigest: string | undefined, sources: ComponentSourcesV1 | "missing" | "unreadable", live: (path: string) => string | null | undefined): ComponentSourceVerdictV1 {
  if (receiptDigest === undefined) return Object.freeze({ kind: "unattested", reason: "receipt-missing" });
  if (sources === "missing") return Object.freeze({ kind: "unattested", reason: "sources-missing" });
  if (sources === "unreadable") return Object.freeze({ kind: "unattested", reason: "sources-unreadable" });
  if (sources.sourceTreeDigest !== receiptDigest) return Object.freeze({ kind: "unattested", reason: "sources-unbound" });
  const changed: ComponentSourceChangeV1[] = [];
  const contract: string[] = [];
  let changedCount = 0;
  for (const [path, recorded] of sources.rows) {
    const current = live(path);
    if (current === recorded) continue;
    changedCount++;
    if (isHostGuestContractPathV1(path)) contract.push(path);
    if (changed.length < MAXIMUM_CHANGES) changed.push(Object.freeze({ path, recorded, live: current ?? null }));
  }
  if (changedCount === 0) return Object.freeze({ kind: "current" });
  const subjects = hostGuestContractSubjectsV1(contract);
  return Object.freeze({ kind: "stale", changedCount, changed: Object.freeze(changed), contractChangedCount: subjects.count, contractChanged: subjects.paths });
}

/** #️⃣ The live digest of a regular file, null for absence and undefined for an unprovable observation. */
export function liveSourceSha256V1(repoRoot: string, path: string): string | null | undefined {
  const absolute = join(repoRoot, path);
  try { if (!lstatSync(absolute).isFile()) return undefined; } catch (error) { return (error as NodeJS.ErrnoException).code === "ENOENT" ? null : undefined; }
  try { return createHash("sha256").update(readFileSync(absolute)).digest("hex"); } catch { return undefined; }
}

/** 📂️ Reads one staged module directory's receipt and source list and judges them against the snapshot the run owns, else against the live tree under `repoRoot`. */
export function readComponentSourceVerdictV1(moduleDirectory: string, repoRoot: string, environment: Readonly<Record<string, string | undefined>> = process.env): ComponentSourceVerdictV1 {
  const judged = judgedSourceRootV1(repoRoot, environment);
  let receiptDigest: string | undefined;
  try {
    const path = join(moduleDirectory, COMPONENT_RECEIPT_FILE), info = lstatSync(path);
    if (info.isFile() && info.size <= COMPONENT_RECEIPT_MAX_BYTES) receiptDigest = parseComponentReceiptV1(readFileSync(path, "utf8")).sourceTreeDigest;
  } catch { receiptDigest = undefined; }
  let sources: ComponentSourcesV1 | "missing" | "unreadable";
  const path = join(moduleDirectory, COMPONENT_SOURCES_FILE);
  let text: string | undefined;
  try { text = lstatSync(path).isFile() ? readFileSync(path, "utf8") : undefined; } catch { text = undefined; }
  if (text === undefined) sources = "missing";
  else try { sources = parseComponentSourcesV1(text); } catch { sources = "unreadable"; }
  return componentSourceVerdictV1(receiptDigest, sources, (source) => liveSourceSha256V1(judged, source));
}

/** 🌳️ Reads and judges component sources with bounded streaming concurrency and cancellation. */
export async function readComponentSourceVerdictAsyncV1(moduleDirectory: string, repoRoot: string, environment: Readonly<Record<string, string | undefined>> = process.env, signal?: AbortSignal, progress?: (done: number, total: number) => void): Promise<ComponentSourceVerdictV1> {
  signal?.throwIfAborted();
  const judged = judgedSourceRootV1(repoRoot, environment);
  let receiptDigest: string | undefined;
  try {
    const path = join(moduleDirectory, COMPONENT_RECEIPT_FILE), info = await lstat(path);
    if (info.isFile() && info.size <= COMPONENT_RECEIPT_MAX_BYTES) receiptDigest = parseComponentReceiptV1(await readFile(path, { encoding: "utf8", signal })).sourceTreeDigest;
  } catch { signal?.throwIfAborted(); }
  let sources: ComponentSourcesV1 | "missing" | "unreadable";
  const path = join(moduleDirectory, COMPONENT_SOURCES_FILE);
  let text: string | undefined;
  try { text = (await lstat(path)).isFile() ? await readFile(path, { encoding: "utf8", signal }) : undefined; } catch { signal?.throwIfAborted(); text = undefined; }
  if (text === undefined) sources = "missing";
  else try { sources = parseComponentSourcesV1(text); } catch { sources = "unreadable"; }
  signal?.throwIfAborted();
  if (receiptDigest === undefined || typeof sources === "string" || sources.sourceTreeDigest !== receiptDigest) return componentSourceVerdictV1(receiptDigest, sources, () => undefined);
  const rows = sources.rows, values: Array<string | null | undefined> = new Array(rows.length);
  const stop = new AbortController();
  const relay = () => stop.abort(signal?.reason);
  signal?.addEventListener("abort", relay, { once: true });
  if (signal?.aborted) relay();
  const active = stop.signal;
  let next = 0, done = 0, failed = false, failure: unknown;
  const digest = async (name: string): Promise<string | null | undefined> => {
    active.throwIfAborted();
    const absolute = join(judged, name);
    try { if (!(await lstat(absolute)).isFile()) return undefined; } catch (error) { active.throwIfAborted(); return (error as NodeJS.ErrnoException).code === "ENOENT" ? null : undefined; }
    try {
      const hash = createHash("sha256");
      for await (const chunk of createReadStream(absolute, { signal: active })) hash.update(chunk);
      active.throwIfAborted();
      return hash.digest("hex");
    } catch { active.throwIfAborted(); return undefined; }
  };
  const worker = async () => {
    try {
      for (;;) {
        active.throwIfAborted();
        const index = next++;
        if (index >= rows.length) return;
        values[index] = await digest(rows[index]![0]);
        done += 1;
        if (done % 256 === 0 || done === rows.length) progress?.(done, rows.length);
      }
    } catch (error) {
      if (!failed) { failed = true; failure = error; stop.abort(error); }
    }
  };
  try { await Promise.all(Array.from({ length: Math.min(8, rows.length) }, worker)); }
  finally { signal?.removeEventListener("abort", relay); }
  if (failed) throw failure;
  signal?.throwIfAborted();
  let index = 0;
  return componentSourceVerdictV1(receiptDigest, sources, () => values[index++]);
}

/** 🆕️ The components whose live sources are newer than what their staged module was built from. */
export function componentsWithNewerSourcesV1(modules: Iterable<readonly [string, string]>, repoRoot: string): readonly string[] {
  return [...modules].filter(([, directory]) => readComponentSourceVerdictV1(directory, repoRoot, {}).kind === "stale").map(([pluginId]) => pluginId);
}

/** 🗣️ The refusal text of a verdict in one language, `undefined` for a current module. */
export function componentSourceVerdictTextV1(verdict: ComponentSourceVerdictV1, language: "en" | "de"): string | undefined {
  if (verdict.kind === "current") return undefined;
  if (verdict.kind === "stale") return TEXTS.messages.stale[language].replace("{changedCount}", String(verdict.changedCount)).replace("{path}", verdict.changed[0]!.path);
  return TEXTS.messages[`unattested.${verdict.reason}`][language];
}

/** 🗣️ The refusal text in every language the language protocol chooses (both when it chooses none), joined by ` | `. */
export function componentSourceVerdictNoticeV1(verdict: ComponentSourceVerdictV1, environment: Readonly<Record<string, string | undefined>> = process.env): string | undefined {
  if (verdict.kind === "current") return undefined;
  return noticeLanguagesV1(TEXTS.languages as ("en" | "de")[], environment).map((language) => componentSourceVerdictTextV1(verdict, language)).join(" | ");
}
