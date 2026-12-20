import compatibility from "../../../../../../🏗️build/⌨️command/🛂️admission/🧬️schema/🤝️compatibility.json" with {type:"json"};

/** 🤝️ Whether a repo binary that embeds the contract text `embedded` keeps working against the checkout's `live` text of the same kind. The same rule as the binary (`compatible_with` of the admission, `conforms` of the capacity policy), so a generation built from an older cut counts as long as the binary itself reads the checkout. Never throws; a text that is not JSON never is compatible.
 * @see ../../../../../../🏗️build/⌨️command/🛂️admission/🤝️compatibility/🦀️.rs
 * @see ../../../../../../🏗️build/⌨️command/🛂️admission/🧬️schema/🤝️compatibility.json
 * @see ./🧪️tests/🟦️.ts the vectors of the admission and its independent Python oracle */
export type GreenContractKindV1="facts"|"ledger"|"capacity-policy";

type Json=null|boolean|number|string|readonly Json[]|{readonly [key:string]:Json};
type Facts={facts:Set<string>;optional:Set<string>;required:Set<string>};
const policy=compatibility as {ignoredKeywords:readonly string[];ignoredDefinitions:readonly string[];opaqueKeywords:readonly string[];additiveOptionalProperties:boolean;additiveRequiredUnder:readonly string[]};
const ignored=new Set(policy.ignoredKeywords),hidden=new Set(policy.ignoredDefinitions),opaques=new Set(policy.opaqueKeywords);
const pointer=(segment:string):string=>segment.replace(/~/gu,"~0").replace(/\//gu,"~1");
const object=(value:unknown):value is {readonly [key:string]:Json}=>typeof value==="object"&&value!==null&&!Array.isArray(value);

function walk(value:Json,path:string,opaque:boolean,names:boolean,out:Facts):void{
 if(Array.isArray(value)){
  out.facts.add(`${path}#array`);
  value.forEach((row,index)=>{if(typeof row==="object"&&row!==null)walk(row,`${path}/${index}`,opaque,false,out);else out.facts.add(`${path}[${JSON.stringify(row)}]`);});
 }else if(object(value)){
  out.facts.add(`${path}#object`);
  if(!opaque&&!names&&object(value.properties)){
   const required=new Set(Array.isArray(value.required)?value.required.filter((name):name is string=>typeof name==="string"):[]);
   for(const name of Object.keys(value.properties))(required.has(name)?out.required:out.optional).add(`${path}/properties/${pointer(name)}`);
  }
  for(const [key,child] of Object.entries(value)){
   if(!opaque&&!names&&ignored.has(key))continue;
   if(names&&path.endsWith("/definitions")&&hidden.has(key))continue;
   walk(child,`${path}/${pointer(key)}`,opaque||(!names&&opaques.has(key)),!opaque&&!names&&(key==="properties"||key==="definitions"),out);
  }
 }else out.facts.add(`${path}=${JSON.stringify(value)}`);
}

const factsOf=(document:Json):Facts=>{const out:Facts={facts:new Set(),optional:new Set(),required:new Set()};walk(document,"",false,false,out);return out;};
const delimited=(fact:string,root:string):boolean=>fact.startsWith(root)&&"/=[#".includes(fact.charAt(root.length)||"\0");

/** ⚖️ The compatibility of two parsed contract documents: nothing the binary knows disappeared or changed, and what appeared is only optional properties it did not have (or, below `additiveRequiredUnder`, newly required ones). */
export function greenCompatibleDocumentsV1(embedded:unknown,live:unknown):boolean{
 const known=factsOf(embedded as Json),now=factsOf(live as Json);
 for(const fact of known.facts)if(!now.facts.has(fact))return false;
 const newProperty=(root:string):boolean=>!known.facts.has(`${root}#object`);
 const newRequiredArray=(fact:string):boolean=>{
  const at=fact.lastIndexOf("/required[");
  if(at<0||!fact.endsWith("]"))return false;
  let name:unknown;try{name=JSON.parse(fact.slice(at+"/required[".length,-1));}catch{return false;}
  if(typeof name!=="string")return false;
  const root=`${fact.slice(0,at)}/properties/${pointer(name)}`;
  return now.required.has(root)&&newProperty(root);
 };
 for(const fact of now.facts){
  if(known.facts.has(fact))continue;
  if(!policy.additiveOptionalProperties)return false;
  const optional=[...now.optional].some(root=>delimited(fact,root)&&![...known.facts].some(old=>delimited(old,root)));
  const reads=policy.additiveRequiredUnder.some(under=>delimited(fact,under)&&(newRequiredArray(fact)||[...now.required].some(root=>delimited(fact,root)&&newProperty(root))));
  if(!optional&&!reads)return false;
 }
 return true;
}

const ANNOTATIONS=new Set(["description","title","$comment"]),NAMED=new Set(["properties","patternProperties","definitions","$defs","dependencies"]),DATA=new Set(["const","enum","default","examples"]);
function strip(value:Json,named:boolean):Json{
 if(Array.isArray(value))return value.map(item=>strip(item,false));
 if(!object(value))return value;
 return Object.fromEntries(Object.entries(value).filter(([key])=>named||!ANNOTATIONS.has(key)).map(([key,child])=>[key,!named&&DATA.has(key)?child:strip(child,!named&&NAMED.has(key))]));
}

function ledger(document:unknown):Json|undefined{
 if(!object(document)||!Array.isArray(document["x-contract"]))return undefined;
 const parts:Record<string,Json>={};
 for(const at of document["x-contract"]){
  if(typeof at!=="string")return undefined;
  let node:unknown=document;
  for(const part of at.split("/").slice(1)){
   const key=part.replace(/~1/gu,"/").replace(/~0/gu,"~");
   node=Array.isArray(node)?node[Number(key)]:object(node)?node[key]:undefined;
  }
  if(node===undefined)return undefined;
  parts[at]=strip(node as Json,false);
 }
 return {"x-contract":document["x-contract"] as Json,parts};
}

const kindOf=(value:unknown):number=>value===null?0:typeof value==="boolean"?1:typeof value==="number"?2:typeof value==="string"?3:Array.isArray(value)?4:5;
/** 🔬️ Whether the checkout policy has every key of the compiled one with the same kind of value; values and extra keys are free. */
export function greenPolicyConformsV1(compiled:unknown,checkout:unknown):boolean{
 if(kindOf(compiled)!==kindOf(checkout))return false;
 return !object(compiled)||Object.entries(compiled).every(([name,value])=>object(checkout)&&Object.hasOwn(checkout,name)&&greenPolicyConformsV1(value,checkout[name]));
}

export function greenContractCompatibleV1(kind:GreenContractKindV1,embedded:string,live:string):boolean{
 if(kind==="facts"&&embedded===live)return true;
 try{
  const known=JSON.parse(embedded) as unknown,now=JSON.parse(live) as unknown;
  if(kind==="facts")return greenCompatibleDocumentsV1(known,now);
  if(kind==="capacity-policy")return object(known)&&object(now)&&known.hostCapacity!==undefined&&now.hostCapacity!==undefined&&greenPolicyConformsV1(known.hostCapacity,now.hostCapacity);
  const [a,b]=[ledger(known),ledger(now)];
  return a!==undefined&&b!==undefined&&greenCompatibleDocumentsV1(a,b);
 }catch{return false;}
}
