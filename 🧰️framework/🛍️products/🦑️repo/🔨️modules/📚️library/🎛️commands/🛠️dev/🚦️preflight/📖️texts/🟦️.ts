import {bindCatalogV1,placeholdersV1,textV1,type TextValuesV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import texts from "./🔣️.json" with {type:"json"};

const catalog=bindCatalogV1("playground-preflight",texts);

/** 🔤️ Renders one message with exactly the placeholders it names. */
export function preflightTextV1(language:"en"|"de",key:keyof typeof texts.messages,values:TextValuesV1={}):string{
 const names=new Set(placeholdersV1(texts.messages[key][language]));
 return textV1(catalog.catalog,key,language,Object.fromEntries(Object.entries(values).filter(([name])=>names.has(name))));
}
