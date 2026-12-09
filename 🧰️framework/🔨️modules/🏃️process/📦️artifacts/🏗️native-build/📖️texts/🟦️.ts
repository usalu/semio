import { bindCatalogV1, type TextValuesV1 } from "../../../🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { repoErrorV1, type RepoErrorCodeV1, type RepoErrorV1 } from "../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import { sayV1, type ProgressLevelV1 } from "../../../🏗️build/🗣️language/📣️progress/🟦️.ts";
import catalog from "./🔣️.json" with { type: "json" };

/** 📖️ The texts of native-build: its refusals and progress lines in English and German. */
export const NATIVE_BUILD_TEXTS_V1 = bindCatalogV1("native-build", catalog);

/** 🔑️ Every message key of this catalog. */
export type NativeBuildTextKeyV1 = keyof typeof catalog.messages;

/** 🚨️ Builds a refusal of this catalog as data; the CLI boundary renders it in the resolved language. */
export const refuseNativeBuildV1 = (code: RepoErrorCodeV1, key: NativeBuildTextKeyV1, values: TextValuesV1 = {}, options?: ErrorOptions): RepoErrorV1 => repoErrorV1(NATIVE_BUILD_TEXTS_V1, code, key, values, options);

/** 📢️ Says one line of this catalog as data; the CLI boundary renders it in the resolved language. */
export const sayNativeBuildV1 = (key: NativeBuildTextKeyV1, values: TextValuesV1 = {}, level: ProgressLevelV1 = "info"): void => sayV1(NATIVE_BUILD_TEXTS_V1, key, values, level);
