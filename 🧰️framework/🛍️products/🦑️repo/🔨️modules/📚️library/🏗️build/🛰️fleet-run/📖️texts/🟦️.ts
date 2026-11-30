import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the fleet-by-default commands: the progress line, where a call ran and why it stayed here, in English and German. */
export const FLEET_RUN_TEXTS_V1=bindCatalogV1("fleet-run",texts);

/** 🔑️ Every message key of this catalogue. */
export type FleetRunTextKeyV1=keyof typeof texts.messages;

/** 🌍️ The two languages of the texts. */
export type FleetRunLanguageV1="en"|"de";

/** 🔤️ Renders one message in the chosen language. */
export const fleetRunTextV1=(language:FleetRunLanguageV1,key:FleetRunTextKeyV1,values:TextValuesV1={}):string=>textV1(FLEET_RUN_TEXTS_V1.catalog,key,language,values);
