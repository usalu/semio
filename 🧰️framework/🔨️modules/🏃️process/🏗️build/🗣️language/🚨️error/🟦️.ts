import { CATALOG_LANGUAGES_V1, LanguageTextErrorV1, qualifiedKeyV1, textV1, type CatalogHandleV1, type TextValuesV1 } from "../📖️catalog/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🔢️ The closed set of refusal classes; the class, not the text, decides the exit status. */
export const REPO_ERROR_CODES_V1: readonly string[] = Object.freeze(schema.properties.code.enum);

/** 🏷️ One refusal class. */
export type RepoErrorCodeV1 = "usage" | "invalid" | "missing" | "refused" | "failed" | "breach" | "stale" | "unsupported" | "cancelled" | "stalled" | "unserved" | "consent" | "timeout" | "terminated";

/**
 * 📦️ The wire form of a refusal.
 * @see ./🧬️schema/🔣️.json the schema this shape is written first in
 */
export type RepoErrorDataV1 = Readonly<{ version: 1; code: RepoErrorCodeV1; key: string; values: TextValuesV1 }>;

/** 🚨️ A refusal that carries `{ code, key, values }` and renders nowhere but at the CLI boundary; `message` is a machine line, never English prose. */
export class RepoErrorV1 extends Error {
  readonly code: RepoErrorCodeV1;
  readonly key: string;
  readonly values: TextValuesV1;
  constructor(code: RepoErrorCodeV1, key: string, values: TextValuesV1 = {}, options?: ErrorOptions) {
    super(`${code} ${key} ${JSON.stringify(values)}`, options);
    this.name = "RepoError";
    this.code = code;
    this.key = key;
    this.values = Object.freeze({ ...values });
  }
}

/** 🏗️ Builds a refusal of one catalog message and proves at the throw site that both languages render with exactly these values. */
export function repoErrorV1(handle: CatalogHandleV1, code: RepoErrorCodeV1, key: string, values: TextValuesV1 = {}, options?: ErrorOptions): RepoErrorV1 {
  for (const language of CATALOG_LANGUAGES_V1) textV1(handle.catalog, key, language, values);
  return new RepoErrorV1(code, `${handle.id}.${key}`, values, options);
}

/** 🔎️ Recognizes a refusal even when it was built by another instance of this module. */
export function isRepoErrorV1(value: unknown): value is RepoErrorV1 {
  const row = value as Partial<RepoErrorV1> | null;
  return typeof value === "object" && row !== null && (value instanceof RepoErrorV1 || (row.name === "RepoError" && typeof row.code === "string" && typeof row.key === "string" && typeof row.values === "object"));
}

/** 🔑️ Whether a caught value is the refusal of one of these message keys of `handle`'s catalog; the key, never the machine line in `message`, tells which refusal it is. */
export function isRepoErrorOfV1(value: unknown, handle: CatalogHandleV1, ...keys: readonly string[]): value is RepoErrorV1 {
  return isRepoErrorV1(value) && keys.some((key) => value.key === `${handle.id}.${key}`);
}

/** 📥️ Reads the wire form of a refusal and admits only a schema-valid one. */
export function readRepoErrorDataV1(value: unknown): RepoErrorDataV1 {
  const row = value as Record<string, unknown> | null;
  const pattern = new RegExp(schema.properties.key.pattern, "u");
  if (typeof row !== "object" || row === null || Array.isArray(row)) throw new TypeError("repo-error:shape");
  const unknownName = Object.keys(row).find((name) => !["version", "code", "key", "values"].includes(name));
  if (unknownName !== undefined || row.version !== 1 || !REPO_ERROR_CODES_V1.includes(row.code as string) || typeof row.key !== "string" || !pattern.test(row.key)) throw new TypeError("repo-error:shape");
  const values = row.values as Record<string, unknown> | null;
  if (typeof values !== "object" || values === null || Array.isArray(values) || Object.values(values).some((entry) => typeof entry !== "string" && typeof entry !== "number")) throw new TypeError("repo-error:values");
  return Object.freeze({ version: 1, code: row.code as RepoErrorCodeV1, key: row.key, values: Object.freeze({ ...(values as TextValuesV1) }) });
}

/** 📤️ The wire form of a refusal. */
export function repoErrorDataV1(error: RepoErrorV1): RepoErrorDataV1 {
  return readRepoErrorDataV1({ version: 1, code: error.code, key: error.key, values: error.values });
}

/** 🧩️ The text of a refusal this process cannot render from its own catalogs (a key from a process on newer code, or from an unregistered namespace): the qualified key, then the values sorted by name as `{name=value, …}`, each value cut at 120 characters; the same in every language. Rendering must never hide the refusal it renders.
 * @see ./🧬️schema/🔣️.json the schema that defines this format */
export function foreignRepoErrorTextV1(error: Pick<RepoErrorV1, "key" | "values">): string {
  const names = Object.keys(error.values).sort();
  return names.length === 0 ? error.key : `${error.key} {${names.map((name) => `${name}=${String(error.values[name]).slice(0, 120)}`).join(", ")}}`;
}

/** 🖨️ Renders a refusal in one language from the catalog its key names; this is the CLI boundary's job and nobody else's. A key, a namespace or a placeholder set this process does not know renders as `foreignRepoErrorTextV1` instead of throwing; an absent language still throws, because that is the caller's mistake. */
export function renderRepoErrorV1(error: Pick<RepoErrorV1, "key" | "values">, language: string): string {
  try {
    const { handle, key } = qualifiedKeyV1(error.key);
    return textV1(handle.catalog, key, language, error.values);
  } catch (caught) {
    if (caught instanceof LanguageTextErrorV1 && ["unknown-key", "unknown-catalog", "unknown-placeholder", "missing-placeholder"].includes(caught.reason)) return foreignRepoErrorTextV1(error);
    throw caught;
  }
}

/** 🗨️ The text of any caught value for a person: a refusal renders from its catalog in `language`, anything else is its own `message`. Never the machine line of a refusal. */
export function errorTextV1(error: unknown, language: string): string {
  return isRepoErrorV1(error) ? renderRepoErrorV1(error, language) : String((error as Error | undefined)?.message ?? error);
}

/** 🗨️ {@link errorTextV1} in every catalog language, joined by ` / `, for a value that carries no language of its own (a row of a report). */
export function errorTextsV1(error: unknown): string {
  return isRepoErrorV1(error) ? CATALOG_LANGUAGES_V1.map((language) => renderRepoErrorV1(error, language)).join(" / ") : String((error as Error | undefined)?.message ?? error);
}

/** 🚪️ The exit status of a refusal class: usage mistakes are 2, a request the fleet did not serve in time is 75 (temporary failure, try again later), a machine that has not given the file access consent is 4 (the consent code of the fleet provision script), an interrupt is 130, a termination 143, a timeout 124 (as in the read oracle), everything else 1. */
export function repoErrorExitCodeV1(code: RepoErrorCodeV1): number {
  return code === "usage" ? 2 : code === "unserved" ? 75 : code === "consent" ? 4 : code === "cancelled" ? 130 : code === "terminated" ? 143 : code === "timeout" ? 124 : 1;
}
