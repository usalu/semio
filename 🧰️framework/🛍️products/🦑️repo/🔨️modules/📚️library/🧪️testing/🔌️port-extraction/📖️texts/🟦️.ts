import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {repoErrorV1,type RepoErrorCodeV1,type RepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the port extraction helper: refusals in English and German. */
export const PORT_EXTRACTION_TEXTS_V1=bindCatalogV1("port-extraction",texts);

/** 🔑️ Every message key of this catalogue. */
export type PortExtractionTextKeyV1=keyof typeof texts.messages;

/** 🔤️ Renders one message in the chosen language. */
export const portExtractionTextV1=(language:"en"|"de",key:PortExtractionTextKeyV1,values:TextValuesV1={}):string=>textV1(PORT_EXTRACTION_TEXTS_V1.catalog,key,language,values);

/** 🚨️ Builds one refusal of this catalogue as data; the boundary renders it in the resolved language. */
export const refusePortExtractionV1=(code:RepoErrorCodeV1,key:PortExtractionTextKeyV1,values:TextValuesV1={}):RepoErrorV1=>repoErrorV1(PORT_EXTRACTION_TEXTS_V1,code,key,values);
