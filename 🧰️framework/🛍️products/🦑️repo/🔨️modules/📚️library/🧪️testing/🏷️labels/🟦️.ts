/** 🏷️ Product labels by reference: a journey names where the product keeps a label (`<catalogue>:<path>`), and the label is read from that catalogue in the language of the run, so a display-name rename in the catalogue reaches every journey and every language at once and no journey spells a label.
 * @see ./🧬️schema/🔣️.json */
import {bindCatalogV1,textV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 📐️ The closed policy of label references. */
export const LABEL_POLICY_V1=schema.definitions.Policy.const;
/** 📖️ The English and German texts of label refusals. */
export const LABEL_TEXTS_V1=bindCatalogV1("labels",texts);

/** 🌍️ A language of a label. */
export type LabelLanguageV1="en"|"de";
/** 🎓️ A terminology of a label. */
export type LabelTerminologyV1="normal"|"beginner";
/** 🔗️ A label reference, `<catalogue>:<path>`. */
export type LabelReferenceV1=string;
/** 📚️ The product's catalogues by name: each returns its tree in one language (a catalogue that holds every language in one tree returns the same tree for both). */
export type LabelCataloguesV1=Readonly<Record<string,(language:LabelLanguageV1)=>unknown>>;
/** 🧭️ A parsed reference. */
export type LabelPathV1=Readonly<{catalogue:string;segments:readonly Readonly<{kind:"name"|"select";key:string}>[]}>;

/** 🧾️ A label refusal with its reason in English and German. */
export class LabelRefusalV1 extends Error{
 readonly en: string;
 readonly de: string;
 constructor(en:string,de:string){super(`${en} / ${de}`); this.en=en;this.de=de;}
}
const refuse=(key:string,values:Readonly<Record<string,string>>)=>new LabelRefusalV1(textV1(LABEL_TEXTS_V1.catalog,key,"en",values),textV1(LABEL_TEXTS_V1.catalog,key,"de",values));
const reference=new RegExp(schema.definitions.Reference.pattern,"u");

/** 🛂️ Parses `<catalogue>:<path>` into its catalogue and path segments. */
export function parseLabelReferenceV1(value:string):LabelPathV1{
 if(typeof value!=="string"||value.length>schema.definitions.Reference.maxLength||!reference.test(value))throw refuse("reference.invalid",{reference:String(value).slice(0,300)});
 const colon=value.indexOf(":"),segments=[...value.slice(colon+1).matchAll(/\[([^\]]+)\]|([^.[\]]+)/gu)].map(match=>match[1]!==undefined?{kind:"select" as const,key:match[1]}:{kind:"name" as const,key:match[2]!});
 if(segments.length>LABEL_POLICY_V1.maximumDepth)throw refuse("reference.invalid",{reference:value});
 return Object.freeze({catalogue:value.slice(0,colon),segments:Object.freeze(segments)});
}

const record=(value:unknown):value is Record<string,unknown>=>value!==null&&typeof value==="object"&&!Array.isArray(value);

function leaf(value:unknown,language:LabelLanguageV1,terminology:LabelTerminologyV1,depth=0):string|undefined{
 if(typeof value==="string")return value;
 if(!record(value)||depth>LABEL_POLICY_V1.maximumDepth)return undefined;
 for(const key of [language,terminology,...LABEL_POLICY_V1.wrappers])if(key in value)return leaf(value[key],language,terminology,depth+1);
 return undefined;
}

/** 🏷️ The label a reference names, in `language` and `terminology` (default `normal`): the catalogue tree is walked by name and by `[key]` selection, and the leaf is unwrapped through its language, terminology, `native` and `label` levels. Every miss is refused with the place it happened, in English and German. */
export function resolveLabelV1(catalogues:LabelCataloguesV1,value:LabelReferenceV1,language:LabelLanguageV1,terminology:LabelTerminologyV1="normal"):string{
 const path=parseLabelReferenceV1(value),source=catalogues[path.catalogue];
 if(source===undefined)throw refuse("catalogue.unknown",{reference:value,catalogue:path.catalogue});
 let node:unknown=source(language);const walked:string[]=[];
 for(const segment of path.segments){
  walked.push(segment.kind==="select"?`[${segment.key}]`:segment.key);
  node=segment.kind==="name"?record(node)?node[segment.key]:undefined:Array.isArray(node)?node.find(row=>record(row)&&LABEL_POLICY_V1.selectorKeys.some(key=>row[key]===segment.key)):record(node)?node[segment.key]:undefined;
  if(node===undefined)throw refuse("path.missing",{reference:value,at:walked.join(".").replaceAll(".[","["),language});
 }
 const text=leaf(node,language,terminology);
 if(text===undefined||text.trim()==="")throw refuse("leaf.invalid",{reference:value,language});
 return text;
}

/** 🌐️ The label in both languages, for messages and for law tests that compare languages. */
export function resolveLabelPairV1(catalogues:LabelCataloguesV1,value:LabelReferenceV1,terminology:LabelTerminologyV1="normal"):Readonly<Record<LabelLanguageV1,string>>{
 return {en:resolveLabelV1(catalogues,value,"en",terminology),de:resolveLabelV1(catalogues,value,"de",terminology)};
}

/** 🔎️ Every label reference in a document (any string value that parses as one under a key named `name`, `text` or ending in `Label`), so a suite can resolve all of them before it starts a browser. */
export function collectLabelReferencesV1(document:unknown):readonly LabelReferenceV1[]{
 const found=new Set<string>(),visit=(value:unknown,key:string):void=>{
  if(typeof value==="string"){if((key==="name"||key==="text"||key.endsWith("Label"))&&reference.test(value))found.add(value);return;}
  if(Array.isArray(value)){for(const item of value)visit(item,key);return;}
  if(record(value))for(const [name,item] of Object.entries(value))visit(item,name);
 };
 visit(document,"");
 return [...found].sort();
}
