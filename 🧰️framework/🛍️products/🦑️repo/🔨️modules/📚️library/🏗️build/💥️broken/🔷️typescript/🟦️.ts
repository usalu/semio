import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {brokenAddCrateV1,brokenWalkManifestsV1,type BrokenCheckV1,type BrokenErrorV1,type BrokenIndexV1,type BrokenPolicyV1} from "../🟦️.ts";

const rules=policy as BrokenPolicyV1;

/** 🔑️ The id of a TypeScript unit: the folder of its package manifest, prefixed so it never meets a crate name. */
export const brokenTypescriptUnitV1=(directory:string):string=>"ts:"+directory;

/** 🗺️ The TypeScript packages of a checkout: every folder with a package manifest below the declared roots (excluded folders skipped), as the same index shape the crates use (`byDirectory`: folder to unit id; no dependency edges, the type checker follows imports itself). */
export function brokenTypescriptIndexV1(root:string,limits:BrokenPolicyV1=rules):BrokenIndexV1{
 return brokenIndexesV1(root,limits,false).typescript;
}

/** 🗺️ Both indexes of a checkout from one walk: the crates (`Cargo.toml`) and the TypeScript packages (`package.json`); with `crates` false the manifests of crates are not read. */
export function brokenIndexesV1(root:string,limits:BrokenPolicyV1=rules,crates:boolean=true):Readonly<{rust:BrokenIndexV1;typescript:BrokenIndexV1}>{
 const rustDirectories=new Map<string,string>(),dependencies=new Map<string,readonly string[]>(),typescriptDirectories=new Map<string,string>();
 brokenWalkManifestsV1(root,limits,(directory,name)=>{
  if(name===limits.typescript.projectManifest&&directory!=="")typescriptDirectories.set(directory,brokenTypescriptUnitV1(directory));
  else if(crates&&name==="Cargo.toml"){let text:string;try{text=readFileSync(join(root,directory,name),"utf8");}catch{return;}brokenAddCrateV1(rustDirectories,dependencies,directory,text);}
 });
 return {rust:{byDirectory:rustDirectories,dependencies},typescript:{byDirectory:typescriptDirectories,dependencies:new Map()}};
}

/** 📘️ Whether a path is a TypeScript source the type checker reads. */
export const brokenIsTypescriptV1=(path:string,limits:BrokenPolicyV1=rules):boolean=>limits.typescript.extensions.some(extension=>path.endsWith(extension));

/** 🎯️ The package a path belongs to: the nearest ancestor folder with a package manifest. */
export function brokenTypescriptOwnerV1(path:string,index:BrokenIndexV1):Readonly<{unit:string;dir:string}>|undefined{
 let directory=dirname(path);
 while(directory!=="."&&directory!=="/"&&directory!==""){
  const unit=index.byDirectory.get(directory);
  if(unit!==undefined)return {unit,dir:directory};
  const parent=dirname(directory);
  if(parent===directory)break;
  directory=parent;
 }
 return undefined;
}

/** 🔬️ Reads the JSON result of `repo typecheck --json` (anything before the first brace is ignored): the first diagnostic of every package that has one in a checked file (a file the call named or an importer of one; pre-existing errors elsewhere are not this change's), the packages that were checked and whether the run passed. A text that is not a result gives `undefined`. */
export function brokenParseTypecheckV1(text:string,index:BrokenIndexV1,limits:BrokenPolicyV1=rules):Readonly<{check:BrokenCheckV1;units:ReadonlySet<string>}>|undefined{
 const start=text.indexOf("{");
 if(start<0)return undefined;
 let result:{status?:string;diagnostics?:{file?:string;line?:number;code?:string;message?:string;checked?:boolean}[]};
 try{result=JSON.parse(text.slice(start));}catch{return undefined;}
 if(result.status!=="passed"&&result.status!=="failed")return undefined;
 const errors=new Map<string,BrokenErrorV1>(),units=new Set<string>();
 for(const item of result.diagnostics??[]){
  if(item.checked!==true)continue;
  const owner=item.file===undefined||item.file===""?undefined:brokenTypescriptOwnerV1(item.file,index);
  if(owner===undefined)continue;
  units.add(owner.unit);
  if(!errors.has(owner.unit))errors.set(owner.unit,{...item.code===undefined?{}:{code:item.code},message:(item.message??"").slice(0,limits.limits.messageCharacters),file:item.file!,...item.line===undefined?{}:{line:item.line}});
 }
 return {check:{errors,built:new Set(),finished:result.status==="passed"},units};
}
