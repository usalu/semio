import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {TEST_RUST_POLICY_V1,testRustArgumentsV1,type TestRustTargetV1} from "../🟦️.ts";

export type RetainedRustSelectorV1=Readonly<{version:1;digest:string;manifest:string;package:string;target:TestRustTargetV1;filter:string}>;
type CargoTarget=Readonly<{name:string;kind:readonly string[];test:boolean;src_path:string}>;
export type RetainedRustCargoMetadataV1=Readonly<{workspace_root:string;workspace_members:readonly string[];packages:readonly Readonly<{id:string;name:string;manifest_path:string;targets:readonly CargoTarget[]}>[]}>;
type Refusal="request"|"source"|"package"|"target";
type SourceKind="directory"|"file";

const libraries=new Set(["lib","rlib","dylib","cdylib","staticlib","proc-macro"]);
const refuse=(reason:Refusal):never=>{throw Object.assign(Error(reason),{reason});};

/** 🎯️ Decodes the closed selector before opening any worker source. */
export function readRetainedRustSelectorV1(value:unknown):RetainedRustSelectorV1{
 if(validateJsonSchemaSubset(schema.definitions.RetainedSelector,value,schema).length)refuse("request");
 const request=value as RetainedRustSelectorV1;
 return Object.freeze({...request,target:Object.freeze({...request.target})});
}

type Held=Readonly<{root:string;digest:string}>;
type Physical=(path:string,kind:SourceKind)=>string|undefined;

function resolveRetainedRustTargetV1(value:unknown,held:Held,metadata:RetainedRustCargoMetadataV1,physical:Physical){
 const request=readRetainedRustSelectorV1(value);
 const manifest=join(held.root,request.manifest);
 const within=(path:string):string|undefined=>{
  if(!isAbsolute(path))return;
  const resolved=physical(path,"file");
  if(resolved===undefined||!isAbsolute(resolved))return;
  const local=relative(held.root,resolved);
  if(local!==""&&local!==".."&&!local.startsWith(".."+sep)&&!isAbsolute(local))return resolved;
 };
 if(held.digest!==request.digest||!isAbsolute(held.root)||physical(held.root,"directory")!==held.root||physical(manifest,"file")!==manifest||
  !isAbsolute(metadata.workspace_root)||physical(metadata.workspace_root,"directory")!==dirname(manifest))refuse("source");
 const members=new Set(metadata.workspace_members);
 const packages=metadata.packages.filter(row=>row.name===request.package&&members.has(row.id));
 const owner=packages[0];
 if(packages.length!==1||owner===undefined)return refuse("package");
 if(!within(owner.manifest_path))refuse("source");
 const target=request.target;
 const targets=owner.targets.filter(row=>target.kind==="lib"?row.kind.some(kind=>libraries.has(kind)):row.name===target.name&&row.kind.includes("test"));
 const chosen=targets[0];
 if(targets.length!==1||chosen===undefined||chosen.test!==true||validateJsonSchemaSubset(schema.definitions.RetainedCargoName,chosen.name,schema).length)return refuse("target");
 const source=within(chosen.src_path);
 if(source===undefined)return refuse("source");
 return {request,packageId:owner.id,targetName:chosen.name,source,binary:chosen.name.replaceAll("-","_")};
}

/** 🧊️ Resolves one literal test against metadata discovered by the owner of the retained source. */
export function retainedRustSelectionV1(value:unknown,held:Held,metadata:RetainedRustCargoMetadataV1,physical:Physical){
 const {request,binary}=resolveRetainedRustTargetV1(value,held,metadata,physical);
 const [, ...args]=testRustArgumentsV1(request.target,[{package:request.package,binary,filters:[request.filter]}]).slice(TEST_RUST_POLICY_V1.cargo.prefix.length);
 return Object.freeze({binary,arguments:Object.freeze(["test","--manifest-path",request.manifest,"--offline","--locked",...args])});
}

/** 🦀️ Selects one compile-only executable and its exact Cargo artifact coordinate from the held workspace. */
export function retainedRustExecutablePlanV1(value:unknown,held:Held,metadata:RetainedRustCargoMetadataV1,physical:Physical){
 const {request,packageId,targetName,source,binary}=resolveRetainedRustTargetV1(value,held,metadata,physical);
 if(typeof packageId!=="string"||packageId.length===0||packageId.length>4096)throw Error("Bounded Cargo package identity required");
 const target=Object.freeze({kind:request.target.kind,name:targetName});
 const args=["test","--manifest-path",join(held.root,request.manifest),"--offline","--locked","-p",request.package,
  ...target.kind==="lib"?["--lib"]:["--test",target.name],"--no-run","--message-format=json"];
 return Object.freeze({request,packageId,target,source,binary,cwd:held.root,arguments:Object.freeze(args)});
}
