import policy from "../🔣️.json" with {type:"json"};
import type {RustGraphV1,RustGroupV1,RustPolicyV1,RustSourcePortV1} from "../🟦️.ts";

/** 🌗️ Which target families a piece of source is written for: `wasm` (compiled only for a wasm target, so a native check never sees it) and `native` (compiled only for a native target, so a wasm build never sees it). */
export type RustCfgV1=Readonly<{wasm:boolean;native:boolean}>;
/** 🌓️ One extra pass of the gate: the family it compiles for and the crates it covers, the touched ones apart from their dependents so a failure in the touched ones is found first. */
export type RustFamilyPassV1=Readonly<{family:string;touched:readonly string[];dependents:readonly string[]}>;

const rules=policy as RustPolicyV1;
const quoted=/^(?:"([^"]*)"|r#*"([^"]*)"#*)$/u;

type Node=Readonly<{name:string;value?:string;items:readonly Node[]}>;

const parse=(text:string):readonly Node[]=>{
 let at=0;
 const skip=():void=>{while(at<text.length&&/[\s,]/u.test(text[at]!))at++;};
 const list=():Node[]=>{
  const nodes:Node[]=[];
  for(skip();at<text.length&&text[at]!==")";skip()){
   const start=at;
   while(at<text.length&&/[A-Za-z0-9_]/u.test(text[at]!))at++;
   const name=text.slice(start,at);
   if(name===""){at++;continue;}
   skip();
   if(text[at]==="("){at++;const items=list();if(text[at]===")")at++;nodes.push({name,items});}
   else if(text[at]==="="){at++;skip();const from=at;if(text[at]==='"'){at++;while(at<text.length&&text[at]!=='"')at++;at++;}else while(at<text.length&&!/[\s,)]/u.test(text[at]!))at++;const raw=text.slice(from,at).trim(),match=quoted.exec(raw);nodes.push({name,value:match===null?raw:match[1]??match[2]??"",items:[]});}
   else nodes.push({name,items:[]});
  }
  return nodes;
 };
 return list();
};

const tokenOf=(node:Node):string=>node.value===undefined?node.name:node.name+"="+node.value;

const expressions=(source:string):readonly string[]=>{
 const found:string[]=[],opener=/\bcfg(?:_attr)?\s*!?\s*\(/gu;
 for(let hit=opener.exec(source);hit!==null;hit=opener.exec(source)){
  let depth=1,at=hit.index+hit[0].length;const start=at;
  while(at<source.length&&depth>0){const letter=source[at]!;if(letter==='"'){at++;while(at<source.length&&source[at]!=='"')at++;}else if(letter==="(")depth++;else if(letter===")")depth--;at++;}
  if(depth===0)found.push(source.slice(start,at-1));
 }
 return found;
};

const holds=(nodes:readonly Node[],tokens:readonly string[],negated:boolean):boolean=>nodes.some(node=>node.name==="not"?holds(node.items,tokens,!negated):node.name==="all"||node.name==="any"?holds(node.items,tokens,negated):!negated&&tokens.includes(tokenOf(node)));
const holdsNot=(nodes:readonly Node[],tokens:readonly string[],negated:boolean):boolean=>nodes.some(node=>node.name==="not"?holdsNot(node.items,tokens,!negated):node.name==="all"||node.name==="any"?holdsNot(node.items,tokens,negated):negated&&tokens.includes(tokenOf(node)));

/** 🌗️ Reads every `cfg(...)`, `cfg_attr(...)` and `cfg!(...)` of a source and says which families it is written for: a wasm token that is not negated (or a native token that is negated) makes the code wasm-only, a native token that is not negated (or a wasm token that is negated) makes it native-only. */
export function rustCfgFamiliesV1(source:string,limits:RustPolicyV1=rules):RustCfgV1{
 const wasm=limits.families.cfg.wasm,native=limits.families.cfg.native;
 let isWasm=false,isNative=false;
 for(const text of expressions(source)){
  const nodes=parse(text);
  if(holds(nodes,wasm,false)||holdsNot(nodes,native,false))isWasm=true;
  if(holds(nodes,native,false)||holdsNot(nodes,wasm,false))isNative=true;
 }
 return {wasm:isWasm,native:isNative};
}

const checksTests=(workspace:string,limits:RustPolicyV1):boolean=>(limits.workspaceKinds.find(kind=>workspace.startsWith(kind.prefix))?.checkArguments??limits.gate.checkArguments).includes("--tests");
const shipsAsWasm=(workspace:string,limits:RustPolicyV1):boolean=>limits.workspaceKinds.some(kind=>workspace.startsWith(kind.prefix)&&kind.kind==="artifact");

/** 🌓️ Whether the wasm pass covers a crate: it ships as wasm (its workspace is an artifact workspace) or its source has wasm-gated code. */
export const rustWasmCoversV1=(workspace:string,source:()=>string,limits:RustPolicyV1=rules):boolean=>shipsAsWasm(workspace,limits)||rustCfgFamiliesV1(source(),limits).wasm;

/** 🌓️ The extra passes a changed interface needs. The default pass of the gate compiles the touched crates and their dependents for the host, with tests only where the workspace kind asks for them. Two gaps stay open and are closed here for the touched crates and their direct dependents: a workspace whose default check leaves the tests out (the plugin workspaces) gets a `tests` pass, and every crate that ships as wasm or has wasm-gated code gets a `wasm` pass for the wasm target. Native-gated code is compiled by the host passes. A body-only change needs no pass. */
export function rustFamilyPassesV1(graph:RustGraphV1,input:Readonly<{touched:readonly string[];dependents:readonly Readonly<{crate:string;depth:number}>[]}>,port:Pick<RustSourcePortV1,"text">,limits:RustPolicyV1=rules):readonly RustFamilyPassV1[]{
 const touched=[...input.touched].sort(),direct=input.dependents.filter(row=>row.depth===1).map(row=>row.crate).sort(),passes:RustFamilyPassV1[]=[];
 const wanted=(crate:string,family:string):boolean=>{
  const workspace=graph.workspaces.get(crate)??limits.rootManifest;
  return family==="tests"?!checksTests(workspace,limits):rustWasmCoversV1(workspace,()=>port.text(crate),limits);
 };
 for(const family of Object.keys(limits.families.passes).sort()){
  const one=touched.filter(crate=>wanted(crate,family)),two=direct.filter(crate=>wanted(crate,family));
  if(one.length||two.length)passes.push({family,touched:one,dependents:two});
 }
 return passes;
}

/** 🧱️ The worker groups of the extra passes: per pass and Cargo workspace the touched crates first, then the dependents, at most `groupCrates` each; ids continue after `first`. */
export function rustFamilyGroupsV1(graph:RustGraphV1,passes:readonly RustFamilyPassV1[],first:number,jobs:number,limits:RustPolicyV1=rules):readonly RustGroupV1[]{
 const groups:RustGroupV1[]=[],size=limits.gate.groupCrates;
 for(const pass of passes)for(const crates of [pass.touched,pass.dependents]){
  const byWorkspace=new Map<string,string[]>();
  for(const crate of crates){const workspace=graph.workspaces.get(crate)??limits.rootManifest;byWorkspace.set(workspace,[...byWorkspace.get(workspace)??[],crate]);}
  for(const [workspace,members] of [...byWorkspace].sort((x,y)=>x[0]<y[0]?-1:1))for(let at=0;at<members.length;at+=size)groups.push({id:first+groups.length,crates:members.slice(at,at+size),jobs,workspace,family:pass.family});
 }
 return groups;
}

/** 🧮️ The cargo arguments of an extra pass (after `--`), the check of its family. */
export const rustFamilyArgumentsV1=(family:string,limits:RustPolicyV1=rules):readonly string[]=>(limits.families.passes as Readonly<Record<string,Readonly<{checkArguments:readonly string[]}>>>)[family]!.checkArguments;
