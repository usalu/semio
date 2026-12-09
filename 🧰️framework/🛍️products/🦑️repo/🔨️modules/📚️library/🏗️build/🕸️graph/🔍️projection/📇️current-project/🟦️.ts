import {assembleGenerationStreamV1,walkGenerationClosureV1,type GenerationAssemblyGlobalV1} from "../../🕰️generations/🧩️assembly/🟨️.mjs";
import {isObject,sha256,unpack} from "../../🕰️generations/🧱️guards/🟨️.mjs";
import {readGenerationFragmentV1} from "../../🕰️generations/📖️documents/🟨️.mjs";
import {graphDeclarationV1} from "../../🔐️authority/🟦️.ts";
import {readBuildGraphV1} from "../../📜️contract/🟦️.ts";
import {collectPortableGraphInputsV1,expandPortableGraphInputsV1,pinPortableGraphInputsV1} from "../../📁️workspace/🟦️.ts";
import {captureInferenceInventoryReferencesV1} from "../../../👁️observation/📥️reuse/🟨️.mjs";
import {captureCargoLockInventoryV1,captureSourceInputInventoryV1} from "../../../📥️inputs/📋️data/📥️load/🟨️.mjs";
import transport from "../../🕰️generations/📖️documents/📡️worker/🔣️.json" with {type:"json"};
import {nativeBuildProjectDocumentV1,nativeCurrentProjectSourceV1,type CurrentProjectInventoryRefV1,type CurrentProjectInventoryV1,type CurrentProjectMemberV1,type CurrentProjectSourceV1} from "../👓️reader/🟦️.ts";
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const policy=transport.definitions.Policy.const;
function decode(input:CurrentProjectSourceV1["member"]):unknown{
 const bytes=Buffer.from(input.base64,"base64");
 if(bytes.length>policy.maximumProjectPackedBytes||bytes.toString("base64")!==input.base64||sha256(bytes)!==input.sha256)throw refuseBuildV1("invalid","graph.exact-retained-graph-fragment-required");
 return unpack(bytes,policy.maximumProjectExpandedBytes);
}

function decodeInventory(input:CurrentProjectInventoryV1,root:string):string[]{
 const bytes=Buffer.from(input.base64,"base64");
 if(bytes.length>policy.maximumProjectInventoryBytes||bytes.toString("base64")!==input.base64||sha256(bytes)!==input.digest)
  throw refuseBuildV1("invalid","graph.exact-retained-graph-inventory-required");
 const value=JSON.parse(new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(bytes));
 return input.namespace==="build-input-closures"?captureSourceInputInventoryV1(value,root).value.files.map(path=>"{workspaceRoot}/"+path):
  ["{workspaceRoot}/Cargo.lock","{workspaceRoot}/"+captureCargoLockInventoryV1(value,root).value.manifest];
}

async function portableProjects(root:string,projects:Record<string,unknown>,check:()=>void,
 load:(inputs:readonly CurrentProjectInventoryRefV1[])=>Promise<readonly CurrentProjectInventoryV1[]|undefined>):Promise<unknown>{
 captureInferenceInventoryReferencesV1(projects);
 const tokens=[...collectPortableGraphInputsV1(projects,check).values()];
 if(tokens.length===0)return projects;
 if(tokens.length>policy.maximumProjectInventories)throw refuseBuildV1("invalid","graph.bounded-project-inventory-required");
 await pinPortableGraphInputsV1(tokens);
 const inventories=await load(tokens.map(({directory,digest})=>({namespace:directory,digest})));
 if(inventories===undefined)throw refuseBuildV1("failed","graph.held-project-inventories-unavailable");
 const expanded=new Map<string,readonly string[]>(),extents=new Map<readonly string[],number>();
 for(const [index,inventory] of inventories.entries()){
  check();
  const files=decodeInventory(inventory,root);
  expanded.set(tokens[index]!.key,files);
  extents.set(files,files.reduce((bytes,file)=>bytes+Buffer.byteLength(file),0));
 }
 let entries=0,bytes=0;
 return expandPortableGraphInputsV1(projects,expanded,check,files=>{
  entries+=files.length;
  bytes+=extents.get(files)!;
  if(entries>policy.maximumProjectExpandedInputEntries||bytes>policy.maximumProjectExpandedInputBytes)throw refuseBuildV1("invalid","graph.bounded-portable-project-inputs-required");
 });
}

function decodeMember(source:CurrentProjectMemberV1){
 const member=readGenerationFragmentV1(decode(source.member));
 if(member.kind!=="project"||member.name!==source.name||member.root!==source.root||member.node?.root!==member.root||
    !member.edges.every((edge:unknown)=>isObject(edge)&&typeof edge.target==="string"))
  throw refuseBuildV1("invalid","graph.scoped-portable-project-required");
 return member;
}

/** 🪪️ Renders a sealed project from a bounded held closure with portable inputs. */
export async function readNativeCurrentProjectV1(root:string,name:string,invocation:ScriptInvocation,control:ResourceLeaseControl,render:boolean){
 const retained=await nativeCurrentProjectSourceV1(root,name,invocation,control,async(projectSource,generation,loadMembers,loadInputs)=>{
  try{
   const global=decode(projectSource.global);
   if(!isObject(global)||!isObject(global.value))return undefined;
   const byName=new Map([[name,decodeMember({name,root:projectSource.root,member:projectSource.member})]]);
   const names=await walkGenerationClosureV1([name],{
    has:()=>true,
    ownerNames:()=>{throw refuseBuildV1("invalid","graph.bounded-project-closure-required");},
    async read(batch){
     checkResourceLeaseControl(control);
     const needed=batch.filter(owner=>!byName.has(owner));
     if(needed.length){
      const fetched=await loadMembers(needed);
      if(fetched===undefined)throw refuseBuildV1("failed","graph.held-project-members-unavailable");
      for(const row of fetched)byName.set(row.name,decodeMember(row));
     }
     return batch.map(owner=>byName.get(owner));
    },
   });
   const stream=assembleGenerationStreamV1({owners:Object.fromEntries([...names].map(owner=>[owner,true])),generation,membership:projectSource.membership},
    {names:[...names],compare:(left,right)=>left.localeCompare(right),signal:control.signal},
    {readGlobal:async()=>global.value as GenerationAssemblyGlobalV1,
     readFragment:async owner=>byName.get(owner)});
   const projects:Record<string,unknown>=Object.create(null);
   for await(const [owner,node] of stream.nodes())projects[owner]=node;
   const {dependencies,externalNodes,unavailable}=await stream.finish();
   const portable=await portableProjects(root,projects,()=>{checkResourceLeaseControl(control);checkScriptInvocation(invocation);},loadInputs);
   return readBuildGraphV1({version:1,projects:portable,dependencies,externalNodes,namedInputs:graphDeclarationV1("../🔣️policy.json").namedInputs,unavailable});
  }catch{
   checkResourceLeaseControl(control);
   checkScriptInvocation(invocation);
   return undefined;
  }
 });
 if(retained===undefined)return undefined;
 checkResourceLeaseControl(control);
 checkScriptInvocation(invocation);
 const graph=retained.value,record=graph.projects[name];
 if(record===undefined)return undefined;
 const document=render?await nativeBuildProjectDocumentV1(root,record,invocation,control):undefined;
 if(render&&document===undefined)return undefined;
 return{generation:retained.generation,owners:retained.owners,modifiedMs:null,stale:retained.stale,unavailable:graph.unavailable??[],record,document};
}
