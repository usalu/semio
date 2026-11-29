import {bindCatalogV1,placeholdersV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the limits check in English and German. */
export const LIMITS_TEXTS_V1=bindCatalogV1("limits",texts);

/** 🔑️ Every message key of this catalogue. */
export type LimitsTextKeyV1=keyof typeof texts.messages;

/** 🔤️ Renders one message in the chosen language. */
export const limitsTextV1=(language:"en"|"de",key:LimitsTextKeyV1,values:TextValuesV1={}):string=>textV1(LIMITS_TEXTS_V1.catalog,key,language,values);

/** 🧵️ Renders one message with exactly the placeholders it names: the facts of a finding are a closed record, each message uses the part it needs. */
export const limitsTextFitV1=(language:"en"|"de",key:LimitsTextKeyV1,values:TextValuesV1):string=>{
 const names=new Set(placeholdersV1(texts.messages[key][language]));
 return limitsTextV1(language,key,Object.fromEntries(Object.entries(values).filter(([name])=>names.has(name))));
};
