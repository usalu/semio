import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {repoErrorV1,type RepoErrorCodeV1,type RepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import shared from "./🔣️.json" with {type:"json"};
import own from "./🔢️counts/🔣️.json" with {type:"json"};

/** 🧩️ The sentences every program reads and those that name counted cases, which only TypeScript says. */
const texts={...shared,messages:{...shared.messages,...own.messages}};

/** 📖️ The texts of `repo stage`: usage, refusals, progress lines and verdicts in English and German. */
export const STAGE_RUN_TEXTS_V1=bindCatalogV1("stage-run",texts);

/** 🔑️ Every message key of this catalogue. */
export type StageRunTextKeyV1=keyof typeof texts.messages;

/** 🔤️ Renders one message in the chosen language. */
export const stageRunTextV1=(language:"en"|"de",key:StageRunTextKeyV1,values:TextValuesV1={}):string=>textV1(STAGE_RUN_TEXTS_V1.catalog,key,language,values);

/** 🚨️ Builds one refusal of this catalogue as data; the command renders it in the resolved language. */
export const refuseStageRunV1=(code:RepoErrorCodeV1,key:StageRunTextKeyV1,values:TextValuesV1={}):RepoErrorV1=>repoErrorV1(STAGE_RUN_TEXTS_V1,code,key,values);

/** 🧭️ Renders the reason of a full walk of an overlay (a refusal of the change journal or a rule of the sync) in the chosen language; an unknown code is shown as it is. */
export const stageRunReasonV1=(language:"en"|"de",code:string,detail?:string):string=>{
 const key=("sync.reason."+code) as StageRunTextKeyV1;
 return key in texts.messages?stageRunTextV1(language,key,texts.messages[key].en.includes("{detail}")?{detail:detail??""}:{}):stageRunTextV1(language,"sync.reason.other",{code,detail:detail??""});
};
