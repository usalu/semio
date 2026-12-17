import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the source snapshot: capture progress, the consistency warning and the result binding in English and German. */
export const SNAPSHOT_TEXTS_V1=bindCatalogV1("snapshot",texts);

/** 🔑️ Every message key of this catalogue. */
export type SnapshotTextKeyV1=keyof typeof texts.messages;

/** 🔤️ Renders one message in the chosen language. */
export const snapshotTextV1=(language:"en"|"de",key:SnapshotTextKeyV1,values:TextValuesV1={}):string=>textV1(SNAPSHOT_TEXTS_V1.catalog,key,language,values);

/** 🧭️ Reports graph snapshot accuracy for a command that used the live checkout. */
export const planningSnapshotTextV1=(language:"en"|"de",key:"verdict.valid"|"verdict.void",values:TextValuesV1):string=>
  snapshotTextV1(language,`planning.${key}`,values);
