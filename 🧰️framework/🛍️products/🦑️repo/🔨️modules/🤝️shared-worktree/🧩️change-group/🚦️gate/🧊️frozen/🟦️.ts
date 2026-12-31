/** 🧊️ The frozen-value check of the gate, on the author's machine: a set that changes a value the list freezes is red with the list's reason, a set that edits the file and leaves the value is not. The list is part of the gate's own text, so only a landing changes it, and a set that carries it is red.
 * @see ../🧬️schema/🧊️frozen.json */
import type {GroupProblemV1} from "../../🟦️.ts";
import list from "../🧬️schema/🧊️frozen.json" with {type:"json"};
import catalogue from "../📖️texts/🔣️.json";

/** 🧾️ One frozen value: the file, a regular expression with one group, the value, why, and who may lift it. */
export type GateFrozenV1=Readonly<{path:string;pattern:string;value:string;reason:Readonly<{en:string;de:string}>;lifts:Readonly<{en:string;de:string}>}>;
/** 📍️ The list itself. */
export const GATE_FROZEN_LIST_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🧬️schema/🧊️frozen.json";
/** 📚️ The frozen values of the repository. */
export const GATE_FROZEN_V1:readonly GateFrozenV1[]=list;

/** 🚪️ Whether a set concerns the check: it holds a listed file or the list. */
export const gateFrozenConcernsV1=(members:readonly string[],frozen:readonly GateFrozenV1[]=GATE_FROZEN_V1):boolean=>members.some(path=>path===GATE_FROZEN_LIST_V1||frozen.some(row=>row.path===path));

const said=(key:"frozenValue"|"frozenList",values:Readonly<Record<"en"|"de",Readonly<Record<string,string>>>>):string=>(["en","de"] as const).map(language=>catalogue.messages[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>values[language][name]??"")).join(" / ");

/** 🧊️ Judges a set: red where a member's value differs from the frozen one and the set made it so; a difference that was there before is reported and holds nothing. An unknown earlier text counts as the frozen value. */
export function gateFrozenV1(members:readonly string[],ports:Readonly<{read(path:string):string|null;previous(path:string):string|null|undefined}>,frozen:readonly GateFrozenV1[]=GATE_FROZEN_V1):Readonly<{red:readonly GroupProblemV1[];elsewhere:readonly GroupProblemV1[]}>{
 const red:GroupProblemV1[]=[],elsewhere:GroupProblemV1[]=[];
 if(members.includes(GATE_FROZEN_LIST_V1))red.push({path:GATE_FROZEN_LIST_V1,reason:said("frozenList",{en:{},de:{}})});
 for(const row of frozen){
  if(!members.includes(row.path))continue;
  const value=(text:string|null):string|undefined=>text===null?undefined:new RegExp(row.pattern,"u").exec(text)?.[1],earlier=ports.previous(row.path),after=value(ports.read(row.path)),before=earlier===undefined?row.value:value(earlier);
  if(after===row.value)continue;
  const found=(language:"en"|"de")=>({path:row.path,value:row.value,found:after??catalogue.messages.frozenGone[language],reason:row.reason[language],who:row.lifts[language]});
  (after===before?elsewhere:red).push({path:row.path,reason:said("frozenValue",{en:found("en"),de:found("de")})});
 }
 return {red,elsewhere};
}

