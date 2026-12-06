import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {repoErrorV1,type RepoErrorCodeV1,type RepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};
import status from "../📋️status/📖️texts/🔣️.json" with {type:"json"};

const messages={...texts.messages,...status.messages};

/** 📖️ The texts of `repo land`: usage, refusals, progress lines, gate verdicts and totals in English and German. */
export const LAND_TEXTS_V1=bindCatalogV1("land",{...texts,messages});

/** 🔑️ Every message key of this catalogue. */
export type LandTextKeyV1=keyof typeof messages;

/** 🌍️ The two languages of the texts. */
export type LandLanguageV1="en"|"de";

/** 🔤️ Renders one message in the chosen language. */
export const landTextV1=(language:LandLanguageV1,key:LandTextKeyV1,values:TextValuesV1={}):string=>textV1(LAND_TEXTS_V1.catalog,key,language,values);

/** ⚠️ The message of a gate that could not be verified: a gate whose test files waited past the capacity bound and did not run says so (`capacity`, retry later), a gate whose scope exceeds the crate cap says it is too large and must be split (`too-large`), a gate whose live baseline did not complete says that no red is proven to be the stage's and that the landing is to be retried (`baseline`), every other unverified gate says its host budget expired. */
export const landUnverifiedKeyV1=(_gate:string,reason?:"capacity"|"too-large"|"baseline"):LandTextKeyV1=>reason==="capacity"?"gate.not-run-capacity":reason==="too-large"?"gate.too-large":reason==="baseline"?"gate.not-verified-baseline":"gate.unverified";

/** 🚨️ Builds one refusal of this catalogue as data; the command renders it in the resolved language. */
export const refuseLandV1=(code:RepoErrorCodeV1,key:LandTextKeyV1,values:TextValuesV1={}):RepoErrorV1=>repoErrorV1(LAND_TEXTS_V1,code,key,values);
