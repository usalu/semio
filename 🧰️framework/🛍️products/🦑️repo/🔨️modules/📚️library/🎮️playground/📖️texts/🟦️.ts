import { bindCatalogV1, type TextValuesV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { repoErrorV1, type RepoErrorCodeV1, type RepoErrorV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import { sayV1, type ProgressLevelV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import catalog from "./🔣️.json" with { type: "json" };

/** 📖️ The texts of playground: its refusals and progress lines in English and German. */
export const PLAYGROUND_TEXTS_V1 = bindCatalogV1("playground", catalog);

/** 🔑️ Every message key of this catalog. */
export type PlaygroundTextKeyV1 = keyof typeof catalog.messages;

/** 🚨️ Builds a refusal of this catalog as data; the CLI boundary renders it in the resolved language. */
export const refusePlaygroundV1 = (code: RepoErrorCodeV1, key: PlaygroundTextKeyV1, values: TextValuesV1 = {}, options?: ErrorOptions): RepoErrorV1 => repoErrorV1(PLAYGROUND_TEXTS_V1, code, key, values, options);

/** 📢️ Says one line of this catalog as data; the CLI boundary renders it in the resolved language. */
export const sayPlaygroundV1 = (key: PlaygroundTextKeyV1, values: TextValuesV1 = {}, level: ProgressLevelV1 = "info"): void => sayV1(PLAYGROUND_TEXTS_V1, key, values, level);
