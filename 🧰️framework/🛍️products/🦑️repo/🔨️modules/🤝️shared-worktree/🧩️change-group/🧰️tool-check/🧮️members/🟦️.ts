/** 🧮️ Evaluates what a module surely reads of its imports while it loads: a member of something that does not exist throws then, and an imported or re-exported name nobody offers fails the load. Whatever cannot be decided from the text stays silent. Pure: the parsed facts and the imported modules are given.
 * @see ./🔌️typescript/🟦️.ts the parser
 * @see ../🟦️.ts */

/** 🔗️ One `.key`, `?.key` or `[literal]` of a chain; `key` null is computed, `chained` continues an optional chain, `of` and `read` are the source texts. */
export type MemberLinkV1=Readonly<{key:string|null;optional:boolean;chained:boolean;line:number;of:string;read:string}>;
/** ⛓️ A chain that starts at a name; `call` when its value is called, constructed or extended. */
export type MemberChainV1=Readonly<{root:string;links:readonly MemberLinkV1[];call:Readonly<{optional:boolean;chained:boolean;line:number;of:string}>|null}>;
/** 🧩️ What a `const` binds. */
export type MemberPatternV1=Readonly<{name:string}>|Readonly<{elements:readonly Readonly<{key:string|null;pattern:MemberPatternV1;defaulted:boolean}>[];line:number}>;
/** 👣️ One thing the load surely does, in order. */
export type MemberStepV1=Readonly<{chain:MemberChainV1|null;bind:MemberPatternV1|null}>;
/** 📥️ One value name an import or re-export needs; `used` when the binding survives type erasure. */
export type MemberImportV1=Readonly<{specifier:string;line:number;form:"default"|"named"|"namespace"|"reexport";name:string;local:string;used:boolean}>;
/** 🔬️ What the parser tells about one source; `mutated` are the names whose members the source writes. */
export type MemberFactsV1=Readonly<{imports:readonly MemberImportV1[];stars:readonly string[];steps:readonly MemberStepV1[];mutated:readonly string[]}>;
/** 📦️ An imported module: a JSON value, or the names a code module offers (`undefined` when they cannot be known). */
export type MemberModuleV1=Readonly<{kind:"json";path:string;value:unknown}>|Readonly<{kind:"code";path:string;names:ReadonlySet<string>|undefined}>;
/** 🐞️ A load that surely fails: a member read of nothing, or a name the module does not offer. */
export type MemberRowV1=Readonly<{line:number;target:string}>&(Readonly<{kind:"missing-member";read:string;of:string}>|Readonly<{kind:"missing-export";name:string;specifier:string}>);

/** 🌫️ A value the text does not decide. */
const UNKNOWN=Symbol("unknown");
/** 📛️ The namespace of a code module. */
class NamespaceV1{readonly names:ReadonlySet<string>|undefined;constructor(names:ReadonlySet<string>|undefined){this.names=names;}}
/** 💥️ Marks a read that throws. */
const THROWS=Symbol("throws");

/** 🔑️ One member of a value that is something: absent is `undefined`, what a prototype offers is unknown. */
function memberOfV1(base:unknown,key:string|null):unknown{
 if(base===UNKNOWN||key===null)return UNKNOWN;
 if(base instanceof NamespaceV1)return base.names===undefined||base.names.has(key)||key in Object.prototype?UNKNOWN:undefined;
 return Object.hasOwn(base as object,key)?(base as Record<string,unknown>)[key]:key in Object(base)?UNKNOWN:undefined;
}

/** 🔎️ The rows of one source. */
export function memberRowsV1(facts:MemberFactsV1,moduleOf:(specifier:string)=>MemberModuleV1|undefined):readonly MemberRowV1[]{
 const rows:MemberRowV1[]=[],bound=new Map<string,Readonly<{value:unknown;target:string}>>(),origins=new Map<string,string>();
 for(const item of facts.imports)if(item.local!=="")origins.set(item.local,item.local);
 const names=(pattern:MemberPatternV1):string[]=>"name" in pattern?[pattern.name]:pattern.elements.flatMap(element=>names(element.pattern));
 for(const step of facts.steps){
  const origin=step.chain===null?undefined:origins.get(step.chain.root);
  if(origin!==undefined&&step.bind!==null&&step.chain!.call===null)for(const name of names(step.bind))origins.set(name,origin);
 }
 const mutated=new Set(facts.mutated.map(name=>origins.get(name)));
 for(const item of facts.imports){
  const module=moduleOf(item.specifier);
  if(module===undefined)continue;
  const offered=module.kind==="code"?module.names:module.value!==null&&typeof module.value==="object"&&!Array.isArray(module.value)?new Set([...Object.keys(module.value),"default"]):undefined;
  if(item.form!=="namespace"&&item.used&&offered!==undefined&&!offered.has(item.name)&&!(module.kind==="json"&&item.name==="default"))rows.push({kind:"missing-export",line:item.line,target:module.path,name:item.name,specifier:item.specifier});
  if(item.local===""||mutated.has(item.local))continue;
  let value:unknown=UNKNOWN;
  if(module.kind==="code"){if(item.form==="namespace")value=new NamespaceV1(module.names);}
  else if(item.form==="default")value=module.value;
  else{
   const space={...typeof module.value==="object"&&!Array.isArray(module.value)?module.value:{},default:module.value};
   value=item.form==="namespace"?space:Object.hasOwn(space,item.name)?(space as Record<string,unknown>)[item.name]:UNKNOWN;
  }
  bound.set(item.local,{value,target:module.path});
 }
 const read=(chain:MemberChainV1,target:string,start:unknown):unknown=>{
  let value=start,short=false;
  for(const link of chain.links){
   if(short&&link.chained)continue;
   short=false;
   if(value===UNKNOWN)return UNKNOWN;
   if(value===undefined||value===null){
    if(link.optional){value=undefined;short=true;continue;}
    rows.push({kind:"missing-member",line:link.line,target,read:link.read,of:link.of});
    return THROWS;
   }
   value=memberOfV1(value,link.key);
  }
  const call=chain.call;
  if(call===null||short&&call.chained)return value;
  if((value===undefined||value===null)&&!call.optional){rows.push({kind:"missing-member",line:call.line,target,read:call.of+"()",of:call.of});return THROWS;}
  return UNKNOWN;
 };
 const bind=(pattern:MemberPatternV1,value:unknown,target:string,of:string):void=>{
  if("name" in pattern){bound.set(pattern.name,{value,target});return;}
  if(value===undefined||value===null){rows.push({kind:"missing-member",line:pattern.line,target,read:"{…} = "+of,of});value=UNKNOWN;}
  for(const element of pattern.elements){
   const member=value===UNKNOWN?UNKNOWN:memberOfV1(value,element.key);
   bind(element.pattern,element.defaulted&&member===undefined?UNKNOWN:member,target,of+"."+(element.key??"…"));
  }
 };
 for(const step of facts.steps){
  const held=step.chain===null?undefined:bound.get(step.chain.root);
  if(held===undefined){if(step.bind!==null)for(const name of names(step.bind))bound.delete(name);continue;}
  const value=read(step.chain!,held.target,held.value);
  if(step.bind!==null)bind(step.bind,value===THROWS?UNKNOWN:value,held.target,step.chain!.links.at(-1)?.read??step.chain!.root);
 }
 return rows;
}
