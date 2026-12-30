import { bindCatalogV1, textV1, type TextValuesV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { repoErrorV1, type RepoErrorCodeV1, type RepoErrorV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import { sayV1, type ProgressLevelV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📣️progress/🟦️.ts";
import catalog from "./🔣️.json" with { type: "json" };

/** 📖️ The texts of the build caching: the refusals of the cache layout, the native orchestration, the cache reset, the Nx daemon service and the wasm-bindgen lock in English and German. */
export const CACHING_TEXTS_V1 = bindCatalogV1("caching", catalog);

/** 🔑️ Every message key of this catalog. */
export type CachingTextKeyV1 = keyof typeof catalog.messages;

/** 🚨️ Builds a refusal of this catalog as data; the CLI boundary renders it in the resolved language. */
export const refuseCachingV1 = (code: RepoErrorCodeV1, key: CachingTextKeyV1, values: TextValuesV1 = {}, options?: ErrorOptions): RepoErrorV1 => repoErrorV1(CACHING_TEXTS_V1, code, key, values, options);

/** 📢️ Says one line of this catalog as data; the CLI boundary renders it in the resolved language. */
export const sayCachingV1 = (key: CachingTextKeyV1, values: TextValuesV1 = {}, level: ProgressLevelV1 = "info"): void => sayV1(CACHING_TEXTS_V1, key, values, level);

/** 🧾️ The typed refusal of a Cargo manifest that does not parse: `texts` names the file and the parser's cause in English and German, and `cause` keeps the parser's error.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🧬️schema/🔣️.json TypedRefusals */
export const refuseCargoManifestV1 = (path: string, cause: unknown): Error => {
  const error = cause instanceof Error ? cause : Error(String(cause)), values = { path, cause: error.message };
  const text = (language: "en" | "de") => textV1(CACHING_TEXTS_V1.catalog, "cargo.unreadable-cargo-manifest", language, values);
  const texts = Object.freeze({ en: text("en"), de: text("de") });
  return Object.assign(Error(texts.en, { cause: error }), { name: "CargoManifestRefused", texts });
};
