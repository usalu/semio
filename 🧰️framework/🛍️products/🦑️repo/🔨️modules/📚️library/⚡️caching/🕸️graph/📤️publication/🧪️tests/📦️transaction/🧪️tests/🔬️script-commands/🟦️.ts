import faults from "../../../🧫️fixtures/🔣️.json";
import { createHash } from "node:crypto";
import { graphResourceLeaseDirectoryV1 } from "../../../../../🏁️startup/🗃️lease-directory/🟦️.ts";
import { callerMachineRootV1 } from "../../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { join } from "node:path";
import { createRequire, syncBuiltinESMExports } from "node:module";
import { receiveScriptProcessInvocation, createRequestedIssuedResourceControlV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { withGraphPublicationLeaseV1, publishGraphTransactionV1, recoverGraphPublicationV1, readGraphPublicationSnapshotV1 } from "../../../../🟦️.ts";
import fixture from "../../🔣️.json";
import type { GraphPublicationFileV1 } from "../../../../🟦️.ts";
import { dirname as scriptModuleDirname, resolve as scriptModuleResolve } from "node:path";
import { pathToFileURL as scriptModulePathToFileUrl } from "node:url";

/** 📍️ Location of the former `📜️script.ts` of this module, kept for code that resolves siblings of its entry. */
const scriptModulePath = scriptModuleResolve(import.meta.dir, "../../📜️script.ts");
const scriptModuleUrl = scriptModulePathToFileUrl(scriptModulePath).href;


const admittedFiles=fixture.files.map((row):GraphPublicationFileV1=>{const name=row.name;if(name!=="project-graph.json"&&name!=="source-maps.json"&&name!=="file-map.json")throw new Error("Closed publication fixture file required");return{name,value:row.value};});
/** 🏃️ Program of the sibling router: the former top-level body of its `📜️script.ts`, kept verbatim. */
export async function runScriptProgram(): Promise<void> {
  const fs=createRequire(scriptModuleUrl)("node:fs"),[mode,directory]=process.argv.slice(2);if(!mode||!directory)throw new Error("Closed publication child action required");
  await receiveScriptProcessInvocation(process.env,async original=>{const machine=callerMachineRootV1(original.capabilities),control=scriptCompilerAdmissionControlV1(original,"nx:publication-child",fixture.phaseMilliseconds);await withGraphPublicationLeaseV1(machine,directory,"c".repeat(64),control,async lease=>{
   if(mode==="stage-interruption"){
    const root=join(directory,"stage-interruption"),tooling="b".repeat(64),prior=admittedFiles.map(row=>({...row,value:{accepted:row.name}}));
    fs.mkdirSync(root);
    await withGraphPublicationLeaseV1(machine,root,tooling,control,token=>publishGraphTransactionV1(token,prior,()=>true));
    const stop=new AbortController(),phase=createRequestedIssuedResourceControlV1(control,0,stop.signal),cause=Error("original stage continuation refused"),link=fs.linkSync;
    let heldPair=false,primaryRetained=false;
    fs.linkSync=(from:string,to:string)=>{
     link(from,to);
     if(!to.endsWith(".prior")||heldPair)return;
     const canonical=fs.lstatSync(from),backup=fs.lstatSync(to);
     heldPair=canonical.ino===backup.ino&&canonical.nlink===2&&backup.nlink===2;
     setImmediate(()=>stop.abort(cause));
    };
    syncBuiltinESMExports();
    try{await withGraphPublicationLeaseV1(machine,root,tooling,phase,token=>publishGraphTransactionV1(token,admittedFiles,()=>true));}
    catch(error){primaryRetained=error===cause;}
    finally{fs.linkSync=link;syncBuiltinESMExports();}
    const originalRestored=prior.every(row=>fs.readFileSync(join(root,row.name),"utf8")===JSON.stringify(row.value));
    console.log(JSON.stringify({heldPair,originalRestored,primaryRetained,parentLive:!original.control.signal.aborted}));
    return;
   }
   if(mode==="faults"){const rows=[],names=fixture.files.map(row=>row.name),tooling="d".repeat(64);for(const row of faults.faults){const root=join(directory,row.phase+"-"+row.at);fs.mkdirSync(root);const rowControl=createRequestedIssuedResourceControlV1(control,0),before=fixture.files.map(value=>({...value,value:{accepted:value.name}}));await withGraphPublicationLeaseV1(machine,root,tooling,rowControl,token=>publishGraphTransactionV1(token,before as any,()=>true));const resource="nx:graph-publication:"+createHash("sha256").update(tooling+"\0"+root).digest("hex"),file=join(graphResourceLeaseDirectoryV1(machine),createHash("sha256").update(resource).digest("hex")+".sqlite"),probe=()=>{const db=new(createRequire(scriptModuleUrl)("node:sqlite").DatabaseSync)(file);try{db.exec("BEGIN EXCLUSIVE");db.exec("ROLLBACK");return true;}catch(error){if(!String((error as Error).message).includes("locked"))throw error;return false;}finally{db.close();}},failure=Object.assign(Error("original "+row.phase+" fault"),{code:row.originalCode}),open=fs.openSync,write=fs.writeSync,rename=fs.renameSync,files=new Map<number,string>();let calls=0,originalCause=false,dispatch=false,refused=false;
   await withGraphPublicationLeaseV1(machine,root,tooling,rowControl,async token=>{(fs as any).openSync=function(path:any,...args:any[]){const fd=open(path,...args);files.set(fd,String(path));return fd;};(fs as any).writeSync=function(fd:number,...args:any[]){const path=files.get(fd);if(path&&names.some(name=>path.includes(name+"~"))&&path.endsWith(".next")){refused=!probe();if(row.phase==="stage"&&++calls===row.at)throw failure;}return write(fd,...args);};(fs as any).renameSync=function(from:any,to:any){if(names.some(name=>String(to)===join(root,name))&&String(from).endsWith(".next")){refused=!probe();if(row.phase==="commit"&&++calls===row.at)throw failure;}return rename(from,to);};syncBuiltinESMExports();try{await publishGraphTransactionV1(token,fixture.files as any,()=>true);dispatch=true;}catch(error){originalCause=error===failure;}finally{(fs as any).openSync=open;(fs as any).writeSync=write;(fs as any).renameSync=rename;syncBuiltinESMExports();}});rows.push({phase:row.phase,at:row.at,originalCode:originalCause?failure.code:null,priorPreserved:names.every(name=>fs.readFileSync(join(root,name),"utf8")===JSON.stringify({accepted:name})),childDispatch:dispatch,leaseRefused:refused,leaseReleased:probe()});}const seed=async(name:string)=>{const root=join(directory,name);fs.mkdirSync(root);await withGraphPublicationLeaseV1(machine,root,tooling,control,token=>publishGraphTransactionV1(token,fixture.files.map(row=>({...row,value:{accepted:row.name}})) as any,()=>true));return root;},root=await seed("rollback"),rename=fs.renameSync,cause=Error("original commit fault"),secondary=Error("original rollback fault");let commits=0,rollbackCauseHeld=false;await withGraphPublicationLeaseV1(machine,root,tooling,control,async token=>{(fs as any).renameSync=function(from:any,to:any){if(String(from).endsWith(".prior"))throw secondary;if(String(from).endsWith(".next")&&names.some(name=>String(to)===join(root,name))&&++commits===3)throw cause;return rename(from,to);};syncBuiltinESMExports();try{await publishGraphTransactionV1(token,fixture.files as any,()=>true);}catch(error){rollbackCauseHeld=error instanceof AggregateError&&error.errors.length===2&&error.errors[0]===cause&&error.errors[1]===secondary;}finally{(fs as any).renameSync=rename;syncBuiltinESMExports();}});const rollbackBackupRetained=fs.readdirSync(root).some((name:string)=>name.endsWith(".prior")),generationRoot=await seed("generation");let changed=false,generationRefused=false;const narrowed=createRequestedIssuedResourceControlV1(control,0),sync=fs.fsyncSync;let armed=false;fs.fsyncSync=function(fd:number){sync(fd);if(!armed&&fs.readdirSync(generationRoot).some((name:string)=>name.endsWith(".prior"))){armed=true;setImmediate(()=>{changed=true;});}};syncBuiltinESMExports();try{await withGraphPublicationLeaseV1(machine,generationRoot,tooling,narrowed,async token=>{try{await publishGraphTransactionV1(token,fixture.files as any,()=>!changed);}catch(error){generationRefused=error instanceof AggregateError&&error.errors.length===2&&error.errors.every(item=>String(item).includes("Original graph publication generation changed"))&&names.every(name=>fs.readFileSync(join(generationRoot,name),"utf8")===JSON.stringify({accepted:name}));}});}finally{fs.fsyncSync=sync;syncBuiltinESMExports();}const interruptionRoot=await seed("interruption"),aborted=new AbortController(),interrupted=createRequestedIssuedResourceControlV1(control,0,aborted.signal);armed=false;fs.fsyncSync=function(fd:number){sync(fd);if(!armed&&fs.readdirSync(interruptionRoot).some((name:string)=>name.endsWith(".prior"))){armed=true;setImmediate(()=>aborted.abort(Error("Original Script process interrupted")));}};syncBuiltinESMExports();let interruptionRefused=false;try{await withGraphPublicationLeaseV1(machine,interruptionRoot,tooling,interrupted,async token=>{try{await publishGraphTransactionV1(token,fixture.files as any,()=>true);}catch(error){interruptionRefused=String(error).includes("Original Script process interrupted")&&names.every(name=>fs.readFileSync(join(interruptionRoot,name),"utf8")===JSON.stringify({accepted:name}))&&!original.control.signal.aborted;}});}finally{fs.fsyncSync=sync;syncBuiltinESMExports();}console.log(JSON.stringify({faults:rows,rollbackCauseHeld,rollbackBackupRetained,generationRefused,interruptionRefused}));return;}
   if(mode==="close"){const results=[];for(const primary of [Error("original metadata write failed"),undefined]){const open=fs.openSync,close=fs.closeSync,write=fs.writeSync,files=new Map<number,string>(),closed=new Set<number>(),secondary=Error("secondary descriptor close failed");let accepted=false;
   (fs as any).openSync=function(path:any,...args:any[]){const fd=open(path,...args);files.set(fd,String(path));return fd;};(fs as any).writeSync=function(fd:number,...args:any[]){if(files.get(fd)?.includes("publication.json~"))throw primary;return write(fd,...args);};(fs as any).closeSync=function(fd:number){const path=files.get(fd);files.delete(fd);const result=close(fd);if(path?.includes("publication.json~")){closed.add(fd);throw secondary;}return result;};syncBuiltinESMExports();try{await publishGraphTransactionV1(lease,fixture.files as any,()=>true);}catch(error){accepted=error===primary;}finally{(fs as any).openSync=open;(fs as any).writeSync=write;(fs as any).closeSync=close;syncBuiltinESMExports();}results.push({primaryRetained:accepted,closed:closed.size===1,secondaryAttached:primary instanceof Error&&(primary as any).graphPublicationCloseErrors?.[0]===secondary});}console.log(JSON.stringify({results}));return;}
   if(mode==="race"){
    const project=join(directory,"project-graph.json"),oldFd=fs.openSync(project,"r"),open=fs.openSync,close=fs.closeSync,files=new Map<number,string>();
    let armed=true,pending:Promise<void>|undefined,refused=false,lockedReplacementRefused=false,priorPreserved=true,retained:unknown;
    try{
     fs.openSync=function(path:string,...args:unknown[]){const fd=open(path,...args);files.set(fd,String(path));return fd;};
     fs.closeSync=function(fd:number){const path=files.get(fd);files.delete(fd);const result=close(fd);if(armed&&path===project){armed=false;pending=publishGraphTransactionV1(lease,fixture.files as any,()=>true);}return result;};
     syncBuiltinESMExports();
     try{refused=readGraphPublicationSnapshotV1(directory,fixture.files.map(row=>row.name as any),lease)===null;}catch{refused=true;}finally{fs.openSync=open;fs.closeSync=close;syncBuiltinESMExports();}
     if(!pending)throw Error("Actual group interleaving not reached");
     try{await pending;}catch(error){
      const lock=error as NodeJS.ErrnoException&{dest?:string};
      if(process.platform!=="win32"||lock.code!==fixture.readerLockedReplacement.refusalCode||lock.dest!==project)throw error;
      lockedReplacementRefused=true;
      priorPreserved=fixture.files.every(row=>fs.readFileSync(join(directory,row.name),"utf8")===JSON.stringify({accepted:row.name}));
     }
     retained=JSON.parse(fs.readFileSync(oldFd,"utf8"));
    }finally{close(oldFd);}
    if(lockedReplacementRefused)await publishGraphTransactionV1(lease,fixture.files as any,()=>true);
    console.log(JSON.stringify({refused,retained,lockedReplacementRefused,priorPreserved,snapshot:readGraphPublicationSnapshotV1(directory,fixture.files.map(row=>row.name as any),lease)}));return;
   }
   if(mode==="foreign"){const target=join(directory,"project-graph.json"),foreign=join(directory,fixture.foreignLink),before=fs.readFileSync(target,"utf8");fs.linkSync(target,foreign);let refused=false;try{await publishGraphTransactionV1(lease,fixture.files as any,()=>true);}catch{refused=true;}try{console.log(JSON.stringify({refused,preserved:fs.readFileSync(target,"utf8")===before&&fs.readFileSync(foreign,"utf8")===before,links:fs.statSync(target).nlink}));}finally{fs.unlinkSync(foreign);}return;}
   if(mode==="recover"){recoverGraphPublicationV1(lease);console.log(JSON.stringify({files:fixture.files.map(row=>JSON.parse(fs.readFileSync(join(directory,row.name),"utf8"))),journal:fs.existsSync(join(directory,"publication.json"))?JSON.parse(fs.readFileSync(join(directory,"publication.json"),"utf8")).phase:null}));return;}
   const phase=mode.startsWith("crash:")?mode.slice(6):null,rename=fs.renameSync,link=fs.linkSync;
   const accepted=admittedFiles.map(row=>({...row,value:{accepted:row.name}}));
   if(phase)await publishGraphTransactionV1(lease,accepted,()=>true);
   if(phase){(fs as any).renameSync=function(from:any,to:any){const value=rename(from,to);if(String(to)===join(directory,"publication.json")){const journal=JSON.parse(fs.readFileSync(to,"utf8"));if(phase==="intent"&&journal.phase==="preparing"||phase==="staged"&&journal.phase==="publishing"||phase==="committed"&&journal.phase==="committed")process.exit(73);}if(phase==="renamed"&&String(from).endsWith(".next")&&fixture.files.some(row=>String(to)===join(directory,row.name)))process.exit(73);return value;};(fs as any).linkSync=function(from:any,to:any){const result=link(from,to);if(phase==="linked")process.exit(73);return result;};syncBuiltinESMExports();}
   try{await publishGraphTransactionV1(lease,mode==="seed"?accepted:admittedFiles,()=>true);const snapshot=readGraphPublicationSnapshotV1(directory,fixture.files.map(row=>row.name as any),lease);console.log(JSON.stringify({snapshot,phase:JSON.parse(fs.readFileSync(join(directory,"publication.json"),"utf8")).phase}));}finally{(fs as any).renameSync=rename;(fs as any).linkSync=link;syncBuiltinESMExports();}
   });});
}
