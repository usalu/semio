import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {storeGateV1} from "../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {createFleetRegistryV1,readFleetMachineV1,signFleetDocumentV1,verifyFleetDocumentV1,type FleetRegistryV1} from "../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {AGENT_MESH_V1} from "../🟦️.ts";

/** 🏪️ The part of the fleet store the mesh uses, `<store>/v1/origins/<origin>/agents/`; tests replace it. */
export type AgentStoreV1=Readonly<{
 open():Promise<boolean>;
 origins():readonly string[];
 names(origin:string,folder:""|"commands"|"events"):readonly string[];
 read(origin:string,name:string):string|undefined;
 write(origin:string,name:string,text:string):void;
 remove(origin:string,name:string):void;
}>;
/** 🔏️ Signing with this machine's fleet keys and verification against the keys the store registers; `undefined` means not yet known. */
export type AgentSigningV1=Readonly<{sign(role:"submit"|"worker",label:string,text:string):string|undefined;verify(origin:string,role:"submit"|"worker",label:string,text:string,signature:string):Promise<boolean|undefined>}>;

/** 🗄️ The store on the file system, asked through the store gate so that a missing or blocked mount answers at once. */
export function fileAgentStoreV1(store:string):AgentStoreV1{
 const base=(origin:string,name="")=>join(store,"v1","origins",origin,"agents",name);
 return Object.freeze({
  open:async()=>await storeGateV1.settle(store)==="ok",
  origins:()=>{try{return readdirSync(join(store,"v1","origins")).sort();}catch{return[];}},
  names:(origin,folder)=>{try{return readdirSync(base(origin,folder)).filter(name=>!name.endsWith(".tmp")).sort();}catch{return[];}},
  read:(origin,name)=>{try{return statSync(base(origin,name)).size>AGENT_MESH_V1.maximumRecordBytes?undefined:readFileSync(base(origin,name),"utf8");}catch{return undefined;}},
  write:(origin,name,text)=>{const file=base(origin,name),temporary=`${file}.${process.pid}.tmp`;mkdirSync(dirname(file),{recursive:true});try{writeFileSync(temporary,text);renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}},
  remove:(origin,name)=>rmSync(base(origin,name),{force:true}),
 });
}

/** 🔐️ The signing of this machine; a checkout without fleet identity signs and verifies nothing. */
export function fleetAgentSigningV1(root:string,store:string):AgentSigningV1{
 let registry:FleetRegistryV1|undefined;
 return Object.freeze({
  sign:(role,label,text)=>signFleetDocumentV1(root,role,label,text)?.signature,
  verify:async(origin,role,label,text,signature)=>{
   const machine=readFleetMachineV1(root);
   if(machine===undefined)return undefined;
   registry??=createFleetRegistryV1({storeRoot:store,group:machine.group});
   const verified=await verifyFleetDocumentV1(registry,origin,role,label,text,signature);
   return verified||registry.status(origin).status!=="pending"?verified:undefined;
  },
 });
}
