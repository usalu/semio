import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{canonicalJsonV1,compareCodePointsV1 as cp}from"../../🧮️fact-codec/🟨️.mjs";

/** 🧬️ The declared components and the components each language uses; the schema file is the single source. */
export const IMPLEMENTATION_COMPONENTS_V1=Object.freeze(structuredClone(schema.definitions.Components.const));
const HEX=/^[0-9a-f]{64}$/u;

/** 🧬️ Admits a vector `{component: digest}`: exactly the declared components, each a SHA-256 hex digest. */
export function componentVectorV1(vector){
 const declared=Object.keys(IMPLEMENTATION_COMPONENTS_V1.components).sort(cp),found=Object.keys(vector??{}).sort(cp);
 if(declared.join()!==found.join())throw refuseBuildV1("invalid","graph.exactly-the-declared-components-required",{declared:declared.join(",")});
 for(const name of declared)if(!HEX.test(vector[name]))throw refuseBuildV1("invalid","graph.hex-digest-required-for-component",{name:String(name)});
 return Object.freeze({...vector});
}

/** 🪪️ The implementation id of one language: the digest of the sorted [component, digest] pairs the language uses. */
export function implementationOfV1(vector,language){
 const used=IMPLEMENTATION_COMPONENTS_V1.languages[language];
 if(!used)throw refuseBuildV1("invalid","graph.declared-language-required",{language:String(language)});
 componentVectorV1(vector);
 return createHash("sha256").update(canonicalJsonV1([...used].sort(cp).map(name=>[name,vector[name]]))).digest("hex");
}

/** 🔬️ The components whose digest differs between two vectors, in code point order. */
export const movedComponentsV1=(before,after)=>Object.keys(IMPLEMENTATION_COMPONENTS_V1.components).sort(cp).filter(name=>before[name]!==after[name]);

/** 🧮️ The implementation id of every language of a vector. */
export const implementationsOfV1=vector=>Object.freeze(Object.fromEntries(Object.keys(IMPLEMENTATION_COMPONENTS_V1.languages).sort(cp).map(language=>[language,implementationOfV1(vector,language)])));

/** 🧩️ Splits owner names by language with `languageOf` and assembles each group under its own implementation id: the views are merged into one whose generation digests the groups in language order, so a component outside a language's list never stales that language's owners. `assemble(names,implementation)` is `assembleOwnerViewV1` bound to the heads and the environment. */
export function assembleByLanguageV1({names,languageOf,vector,assemble}){
 const groups=new Map();
 for(const name of[...new Set(names)].sort(cp)){const language=languageOf(name),list=groups.get(language)??groups.set(language,[]).get(language);list.push(name);}
 const chosen=[],stale=[],missing=[],parts=[];
 for(const language of[...groups.keys()].sort(cp)){
  const view=assemble(groups.get(language),implementationOfV1(vector,language));
  chosen.push(...view.chosen);stale.push(...view.stale);missing.push(...view.missing);parts.push([language,view.generation]);
 }
 chosen.sort((a,b)=>cp(a.name,b.name));stale.sort((a,b)=>cp(a.name,b.name));missing.sort(cp);
 return Object.freeze({chosen,stale,missing,generation:createHash("sha256").update(canonicalJsonV1(parts)).digest("hex"),usable:chosen.length,total:chosen.length+stale.length+missing.length});
}
