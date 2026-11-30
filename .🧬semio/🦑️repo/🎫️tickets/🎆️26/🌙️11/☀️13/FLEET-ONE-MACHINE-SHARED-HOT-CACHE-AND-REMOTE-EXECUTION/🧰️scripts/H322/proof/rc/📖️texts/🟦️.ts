import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

/** 📖️ The texts of the Rust change gate, the dependents query and the held-change board in English and German. */
export const RUST_TEXTS_V1=bindCatalogV1("rust-change",texts);

/** 🔑️ Every message key of this catalogue. */
export type RustTextKeyV1=keyof typeof texts.messages;
/** 🗣️ The languages of the catalogue. */
export type RustLanguageV1="en"|"de";

/** 🔤️ Renders one message in the chosen language. */
export const rustTextV1=(language:RustLanguageV1,key:RustTextKeyV1,values:TextValuesV1={}):string=>textV1(RUST_TEXTS_V1.catalog,key,language,values);
