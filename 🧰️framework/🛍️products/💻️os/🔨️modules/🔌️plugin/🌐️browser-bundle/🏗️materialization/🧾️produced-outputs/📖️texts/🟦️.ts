import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {repoErrorV1,type RepoErrorCodeV1,type RepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the produced-output refusals: what is missing, where, and which owned target produces it, in English and German. */
export const PRODUCED_OUTPUT_TEXTS_V1=bindCatalogV1("produced-outputs",texts);

/** 🔑️ Every message key of this catalogue. */
export type ProducedOutputTextKeyV1=keyof typeof texts.messages;

/** 🔤️ Renders one message in the chosen language. */
export const producedOutputTextV1=(language:"en"|"de",key:ProducedOutputTextKeyV1,values:TextValuesV1={}):string=>textV1(PRODUCED_OUTPUT_TEXTS_V1.catalog,key,language,values);

/** 🚨️ Builds one refusal as data; the command renders it in the resolved language. */
export const refuseProducedOutputV1=(code:RepoErrorCodeV1,key:ProducedOutputTextKeyV1,values:TextValuesV1={}):RepoErrorV1=>repoErrorV1(PRODUCED_OUTPUT_TEXTS_V1,code,key,values);
