import {createHash,randomBytes} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,mkdirSync,openSync,opendirSync,readSync,realpathSync,renameSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {publishFileDurablySyncV1,syncDirectorySyncV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {processRecordAliveV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {isDiskReliefAuthorityV1,isDiskReliefRequestV1,readDiskWatermarkStateV1,type DiskReliefAuthorityV1,type DiskWatermarkFactsV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const folder="disk-relief",authorityFile="disk-relief.authority.json",maximumEntries=128,maximumBytes=256,requestName=/^[a-f0-9]{32}\.json$/u;

type BindingV1=Readonly<{workspace:string;root:string;facts:DiskWatermarkFactsV1}>;

/** 🔗 Binds a relief request to the exact physical workspace, CAS root and volume. */
export function diskReliefScopeV1(binding:BindingV1):string|undefined{
 try{
  const pathIdentity=(path:string)=>{
   const canonical=realpathSync.native(path),record=statSync(canonical,{bigint:true});
   if(!record.isDirectory())throw refuseBuildV1("failed","host-capacity.disk-relief-requires-a-physical-directory");
   return[canonical,record.dev.toString(),record.ino.toString()];
  };
  return createHash("sha256").update(JSON.stringify([pathIdentity(binding.workspace),pathIdentity(binding.root),binding.facts.partition,binding.facts.totalBytes])).digest("hex");
 }catch{return undefined;}
}

function physicalMailbox(path:string):string{
 const facts=lstatSync(path);
 if(!facts.isDirectory()||facts.isSymbolicLink()||process.getuid!==undefined&&facts.uid!==process.getuid())throw refuseBuildV1("invalid","host-capacity.invalid-disk-relief-mailbox");
 return path;
}

function queueDirectory(directory:string,scope:string):string{
 if(!isDiskReliefRequestV1({version:1,scope,targetFreeBytes:1}))throw refuseBuildV1("invalid","host-capacity.invalid-disk-relief-scope");
 return physicalMailbox(join(physicalMailbox(join(directory,folder)),scope));
}

function readBounded(path:string,maximum:number):unknown{
 try{
  const before=lstatSync(path,{bigint:true});
  if(!before.isFile()||before.isSymbolicLink()||before.size>BigInt(maximum))return;
  const descriptor=openSync(path,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
  try{
   const opened=fstatSync(descriptor,{bigint:true});
   if(!opened.isFile()||opened.dev!==before.dev||opened.ino!==before.ino||opened.size!==before.size)return;
   const bytes=Buffer.alloc(maximum+1),count=readSync(descriptor,bytes,0,bytes.length,0);
   if(count===Number(before.size))return JSON.parse(bytes.toString("utf8",0,count)) as unknown;
  }finally{closeSync(descriptor);}
 }catch{}
}

function queueEntries(path:string):Readonly<{names:readonly string[];full:boolean}>{
 const directory=opendirSync(path),names:string[]=[];
 try{
  for(let n=0;n<maximumEntries;n++){
   const entry=directory.readSync();
   if(entry===null)return{names,full:false};
   if(entry.isFile()&&requestName.test(entry.name))names.push(entry.name);
  }
  return{names,full:true};
 }finally{directory.closeSync();}
}

/** 📬️ Offers durable maintenance only to the live enforcing owner of these exact resources. */
export function handOffDiskReliefV1(input:BindingV1&Readonly<{wardenDirectory:string;targetFreeBytes:number;signal?:AbortSignal}>):boolean{
 if(input.signal?.aborted)return false;
 try{
  const scope=diskReliefScopeV1(input),state=readDiskWatermarkStateV1(input.wardenDirectory),target=input.targetFreeBytes;
  const authority=readBounded(join(input.wardenDirectory,authorityFile),maximumBytes);
  if(scope===undefined||state?.mode!=="enforce"||!state.enabled||state.volume?.partition!==input.facts.partition||
     state.volume.totalBytes!==input.facts.totalBytes||!isDiskReliefAuthorityV1(authority)||authority.scope!==scope||
     state.pid!==authority.pid||state.atMs!==authority.atMs||state.thresholds?.targetBytes!==authority.targetBytes||
     !processRecordAliveV1(authority.pid,authority.birthMs)||target>authority.targetBytes||target>input.facts.totalBytes)return false;
  const request={version:1,scope,targetFreeBytes:target};
  if(!isDiskReliefRequestV1(request))return false;
  const directory=queueDirectory(input.wardenDirectory,scope);
  if(queueEntries(directory).full||input.signal?.aborted)return false;
  const name=randomBytes(16).toString("hex");
  publishFileDurablySyncV1(join(directory,name+".stage"),join(directory,name+".json"),Buffer.from(JSON.stringify(request)+"\n"));
  return diskReliefScopeV1(input)===scope;
 }catch{return false;}
}

/** 🪣️ Takes stock of the live owner's durable demands and retires only observed, satisfied events. */
export function pendingDiskReliefV1(wardenDirectory:string,scope:string,facts:DiskWatermarkFactsV1,maximumTarget:number):number{
 try{
  const directory=queueDirectory(wardenDirectory,scope);
  let largest=0;
  for(const name of queueEntries(directory).names){
   const path=join(directory,name),request=readBounded(path,maximumBytes);
   if(!isDiskReliefRequestV1(request)||request.scope!==scope)continue;
   if(request.targetFreeBytes<=facts.freeBytes){
    try{unlinkSync(path);}catch{}
   }else if(request.targetFreeBytes<=Math.min(maximumTarget,facts.totalBytes))largest=Math.max(largest,request.targetFreeBytes);
  }
  return largest;
 }catch{return 0;}
}

/** 🏠 Materializes the warden-owned mailbox. */
export function enableDiskReliefV1(wardenDirectory:string,scope:string):boolean{
 if(!isDiskReliefRequestV1({version:1,scope,targetFreeBytes:1}))return false;
 try{
  const directory=join(wardenDirectory,folder);
  if(mkdirSync(directory,{mode:0o700,recursive:true})!==undefined)syncDirectorySyncV1(wardenDirectory);
  if(mkdirSync(join(physicalMailbox(directory),scope),{mode:0o700,recursive:true})!==undefined)syncDirectorySyncV1(directory);
  queueDirectory(wardenDirectory,scope);
  return true;
 }catch{return false;}
}


/** 📇 Publishes a live, process-bound mailbox offer separately from public watermark status. */
export function publishDiskReliefAuthorityV1(wardenDirectory:string,authority:DiskReliefAuthorityV1|undefined):void{
 const path=join(wardenDirectory,authorityFile);
 if(authority===undefined){
  try{unlinkSync(path);}catch{}
  return;
 }
 if(!isDiskReliefAuthorityV1(authority))throw refuseBuildV1("invalid","host-capacity.invalid-disk-relief-authority");
 const temporary=path+"."+authority.pid.toString()+".tmp";
 writeFileSync(temporary,JSON.stringify(authority),{mode:0o600});
 renameSync(temporary,path);
}
