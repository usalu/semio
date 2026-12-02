import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the compile health record, its scheduled rounds and the fleet status section in English and German. */
export const HEALTH_TEXTS_V1=bindCatalogV1("compile-health",texts);

/** 🔑️ Every message key of this catalogue. */
export type HealthTextKeyV1=keyof typeof texts.messages;

/** 🔤️ Renders one message in the chosen language. */
export const healthTextV1=(language:"en"|"de",key:HealthTextKeyV1,values:TextValuesV1={}):string=>textV1(HEALTH_TEXTS_V1.catalog,key,language,values);
