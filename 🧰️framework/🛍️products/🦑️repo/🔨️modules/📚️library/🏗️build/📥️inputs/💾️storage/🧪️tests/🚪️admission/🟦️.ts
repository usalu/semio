import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {randomBytes} from "node:crypto";
import{requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl}from"@semio-tech/process/leases";
import {AsyncLocalStorage} from "node:async_hooks";
import {resolve} from "node:path";
import {withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {checkScriptInvocation,withScriptInvocationSignalV1,acknowledgeScriptInvocationSignalStopV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import * as api from "../../🟨️.mjs";
import componentSchema from "../../🧬️schema/🔣️.json";
const quota=componentSchema.definitions.OptionalQuota;
const schema=componentSchema.definitions.OptionalLedger;
import corpus from "./🔣️.json";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"build-inputs-storage"});

test("graph writer admission reconciles exactly once before pressure-free work",async()=>withBuildTestInvocationV1(async parent=>{
 const file=ts.createSourceFile("writer.mjs",readFileSync(new URL("../../🟨️.mjs",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),declaration=file.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withGraphFactWriterV1");if(!declaration)throw Error("Actual graph writer admission implementation required");
 const validate=new Ajv({strict:false}).compile(schema.definitions.Maintenance),db=new Database(":memory:");
 try{for(const row of corpus.cases){
  const abort=new AbortController(),cleanup=Error("ledger cleanup"),primary=["undefined","body-undefined"].includes(row.interrupt)?undefined:row.interrupt==="close"?cleanup:Object.freeze(Error("original admission "+row.name));
  await withScriptInvocationSignalV1(parent,abort.signal,async original=>{
   const events:string[]=[],writers=new AsyncLocalStorage<any>(),datasets=new AsyncLocalStorage<any>(),workspace=resolve("/graph-admission-fixture"),control=scriptCompilerAdmissionControlV1(original,"graph:admission-model",20000);let physical=row.availableBytes,censuses=0,maintenance=0,opens=0,storeShared=0,ledgerLive=0,bodyEntered=false,evictions=0;
   db.exec("drop table if exists usage;create table usage(used integer,dirty integer);insert into usage values("+row.usedBytes+","+Number(row.dirty)+")");
   const bindings={schema:componentSchema,writers,datasets,graphDatasetWorkspaceV1:(root:string)=>resolve(root),resolve,repositoryLeaseDirectoryV1:()=>"fixture",randomBytes,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,checkResourceLeaseControl,buildGraphWriterResourceV1:api.buildGraphWriterResourceV1,requireRepositoryBuildGraphWriterV1:()=>{},checkScriptInvocation,requireCurrentRepositoryBuildGraphConsumerV1:()=>{},quotaSchema:quota,buildGraphWriterMaintenanceDueV1:api.buildGraphWriterMaintenanceDueV1,buildGraphOptionalRetirementDueV1:api.buildGraphOptionalRetirementDueV1,
    statSync:()=>({dev:1,ino:1}),nativeStatfsSyncV1:()=>({bsize:1,bavail:physical}),createBuildGraphOptionalQuotaV1:api.createBuildGraphOptionalQuotaV1,
    acquireQueuedResourceLease:async()=>({release:()=>events.push("writer-release")}),
    withRepositoryCommandCustodyV1:(_workspace:string,_image:unknown,body:()=>Promise<unknown>)=>body(),openRepositoryCachePartitionV1:async()=>({root:workspace,recheck:async()=>checkScriptInvocation(original),close:async()=>events.push("image-close")}),
    maintainBuildGraphOptionalCachesV1:async()=>{checkScriptInvocation(original);expect(storeShared).toBe(0);expect(ledgerLive).toBe(0);events.push("maintenance");maintenance++;physical=1140850688;db.exec("update usage set used=12,dirty=0");return true;},
    evictOptionalGraphLruV1:async(_workspace:string,root:string)=>{expect(root).toBe(workspace);expect(storeShared).toBe(1);expect(ledgerLive).toBe(1);evictions++;events.push("lru");return false;},
    withRepositoryCacheStoreV1:async(_root:string,kind:string,invocation:unknown,phase:typeof control,body:(store:any,actualControl:typeof control)=>Promise<unknown>)=>{expect(invocation).toBe(original);requireIssuedResourceControlRefinementV1(control,phase);if(kind!=="graph")return body({control:phase},phase);opens++;storeShared++;events.push("store-open");try{return await body({root:workspace,control:phase,invocation:original,recheck:async()=>checkResourceLeaseControl(phase)},phase);}finally{storeShared--;events.push("store-close");}},
    openOriginalGraphLedgerV1:async()=>{censuses++;events.push("reconcile");await Promise.resolve();if(row.interrupt==="cancel")abort.abort(primary);checkScriptInvocation(original);if(row.interrupt==="undefined")throw primary;db.query("update usage set used=?1,dirty=0").run(maintenance?12:row.ledgerBytes??row.physicalBytes);physical=maintenance?1140850688:row.afterCensusAvailableBytes;ledgerLive++;if(row.interrupt==="cancel-after-census")abort.abort(primary);return {opening:db.query("select used usedBytes,dirty from usage").get(),observe:()=>{const current=db.query("select used usedBytes,dirty from usage").get()as{usedBytes:number;dirty:number};return{...current,dirty:Boolean(current.dirty)};},recount:()=>{db.query("update usage set used=?1,dirty=0").run(row.physicalBytes);const current=db.query("select used usedBytes,dirty from usage").get()as{usedBytes:number;dirty:number};return{...current,dirty:Boolean(current.dirty)};},close:()=>{ledgerLive--;events.push("ledger-close");if(["body","body-undefined","close"].includes(row.interrupt))throw cleanup;}};}
   };
   const run=new Function(...Object.keys(bindings),"return ("+declaration.getText(file).replace(/import\("\.\.\/\.\.\/🧹️cache-gc\/🚀️launch\/🟦️\.ts"\)/gu,"Promise.resolve({launchGraphOptionalCollectorV1:async()=>{}})")+")")(...Object.values(bindings))as(root:string,invocation:unknown,phase:typeof control,body:(store:any)=>Promise<unknown>)=>Promise<unknown>;
   let caught=false,failure:unknown,result:unknown;try{result=await run(workspace,original,control,async()=>{bodyEntered=true;events.push("body");if(["body","body-undefined"].includes(row.interrupt))throw primary;return row.name;});}catch(error){caught=true;failure=error;}
   if(caught && row.interrupt==="none")throw failure;
   if(row.interrupt.startsWith("cancel"))acknowledgeScriptInvocationSignalStopV1(original);
   expect(validate({kind:"full",usedBytes:row.physicalBytes,availableBytes:row.afterCensusAvailableBytes})).toBe(true);
   const oracle=db.query("select (?1>536870912 or ?2<1073741824) due").get(row.physicalBytes,row.afterCensusAvailableBytes)as{due:number};
   expect(Boolean(oracle.due)||row.availableBytes<quota.definitions.DefaultPolicy.const.minimumAvailableBytes).toBe(row.maintenance===1||row.interrupt==="close");
   expect(evictions).toBeLessThanOrEqual((row.ledgerBytes??row.physicalBytes)>quota.definitions.DefaultPolicy.const.lowWaterBytes?1:0);if(row.interrupt==="none")expect(evictions).toBe((row.ledgerBytes??row.physicalBytes)>quota.definitions.DefaultPolicy.const.lowWaterBytes?1:0);expect(censuses).toBe(row.censuses);expect(maintenance).toBe(row.maintenance);expect(opens).toBe(row.opens);expect(storeShared).toBe(0);expect(ledgerLive).toBe(0);expect(caught).toBe(row.interrupt!=="none");
   if(caught)expect(failure).toBe(primary);else expect(result).toBe(row.name);
   expect(bodyEntered).toBe(!["cancel","cancel-after-census","undefined","close"].includes(row.interrupt));if(row.maintenance&&row.opens===2){expect(events.indexOf("ledger-close")).toBeLessThan(events.indexOf("maintenance"));expect(events.indexOf("store-close")).toBeLessThan(events.indexOf("maintenance"));}if(row.interrupt==="none")expect(db.query("select used,dirty from usage").get()).toEqual({used:row.maintenance?12:row.physicalBytes,dirty:0});
   if(row.interrupt==="none"){
    evictions=0;maintenance=0;physical=row.availableBytes;db.exec("update usage set used="+row.usedBytes+",dirty="+Number(row.dirty));
    await (run as unknown as(...rest:unknown[])=>Promise<unknown>)(workspace,original,control,async()=>row.name,undefined,{optionalCaches:false,shared:true});
    expect(evictions,"shared custody of the generation builders reclaims a full quota too").toBe((row.ledgerBytes??row.physicalBytes)>quota.definitions.DefaultPolicy.const.lowWaterBytes?1:0);expect(maintenance).toBe(0);
   }
  });
 }}finally{db.close();}
}),60000);


test("graph writer recovers selected headroom once after optional custody closes",async()=>{
 const file=ts.createSourceFile("writer.mjs",readFileSync(new URL("../../🟨️.mjs",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),declaration=file.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withGraphFactWriterV1");if(!declaration)throw Error("Actual graph writer required");
 const cases=JSON.parse(readFileSync(new URL("./selected-headroom.json",import.meta.url),"utf8")).cases,db=new Database(":memory:");
 try{for(const row of cases){
  const events:string[]=[],writers=new AsyncLocalStorage<any>(),datasets=new AsyncLocalStorage<any>(),control={},invocation={},root="/fixture",original=Object.assign(Error("shortfall"),{code:"graph-headroom-shortfall",headroom:{availableBytes:100,requiredAvailableBytes:1000,retainedOptionalBytes:row.mode==="quota"?2001:row.mode==="malformed"?undefined:100}}),fault=Error("failure");let free=100,images=0,active=0,maintenance=0,selected=0,body=false,cancelled=false;
  const bindings={writers,datasets,schema:{definitions:{GraphWriterLeaseProtocol:{const:{partition:"lease"}}}},quotaSchema:{definitions:{DefaultPolicy:{const:{minimumAvailableBytes:1000,maximumBytes:2000,lowWaterBytes:100}}}},resolve,randomBytes,graphDatasetWorkspaceV1:()=>root,requireCurrentRepositoryBuildGraphConsumerV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},checkResourceLeaseControl:()=>{if(cancelled)throw fault;},requireRepositoryBuildGraphWriterV1:()=>{},repositoryLeaseDirectoryV1:()=>root,buildGraphWriterResourceV1:()=>"fixture",statSync:()=>({dev:1,ino:1}),nativeStatfsSyncV1:()=>({bsize:1,bavail:free}),buildGraphOptionalRetirementDueV1:()=>false,createBuildGraphOptionalQuotaV1:()=>({}),evictOptionalGraphLruV1:async()=>false,
   openRepositoryCachePartitionV1:async(_workspace:string,kind:string)=>{const lease=kind==="lease",id=lease?0:++images;if(!lease){active++;events.push("open-"+id);}return{root,recheck:async()=>{},close:async()=>{if(!lease){active--;events.push("close-"+id);if(row.mode==="maintenance-close"&&id===1||row.mode==="recovery-close"&&id===2)throw fault;}}};},
   withRepositoryCommandCustodyV1:async(_workspace:string,_image:unknown,run:()=>Promise<unknown>)=>run(),maintainBuildGraphOptionalCachesV1:async()=>{maintenance++;events.push("optional");if(row.mode==="failure")throw fault;if(maintenance===1||row.mode==="retry-shortfall")throw original;if(row.mode==="pressure-returned")free=900;return false;},
   recoverRepositoryCachePartitionSelectedHeadroomV1:async(_workspace:string,image:any,actual:unknown,request:any)=>{selected++;events.push("selected");expect(active).toBe(1);expect(events.indexOf("close-1")).toBeLessThan(events.indexOf("selected"));expect(image.root).toBe(root);expect(actual).toBe(control);expect(request).toEqual({minimumAvailableBytes:1000,wait:false});if(row.mode==="selected-failure")throw fault;if(row.mode==="cancelled")cancelled=true;if(row.mode==="invalid-result")return{acquired:true};if(row.mode==="busy")return{acquired:false,availableBytes:100,retiredBytes:0,retiredFiles:0};free=row.mode==="insufficient"?500:1000;return{acquired:true,availableBytes:free,retiredBytes:free-100,retiredFiles:1};},
   acquireQueuedResourceLease:async()=>({release:()=>{}}),withRepositoryCacheStoreV1:async(_root:string,_kind:string,_invocation:unknown,_control:unknown,run:(store:any,actual:unknown)=>Promise<unknown>)=>run({root,invocation,control,recheck:async()=>{}},control),openOriginalGraphLedgerV1:async()=>({opening:{usedBytes:0},unavailable:false,close:()=>{}})};
  const run=new Function(...Object.keys(bindings),"return ("+declaration.getText(file).replace(/import\("\.\.\/\.\.\/🧹️cache-gc\/🚀️launch\/🟦️\.ts"\)/gu,"Promise.resolve({launchGraphOptionalCollectorV1:async()=>{}})")+")")(...Object.values(bindings));
  let error:unknown;try{await run(root,invocation,control,async()=>{body=true;return true;});}catch(caught){error=caught;}
  const i=row.input,oracle=db.query("select (?1 and ?2 and ?3 and ?4 and ?5 and coalesce(?6>=1000,0) and ?7 and ?8>=1000) body, (?1 and ?2 and ?3) selected").get(i.physicalShortfall,i.quotaWithinLimit,i.maintenanceCloseSucceeds,i.selectedSucceeds,i.selectedAcquired,i.selectedAvailable,i.retrySucceeds,i.retryAvailable)as{body:number;selected:number};
  expect(body,row.mode).toBe(Boolean(oracle.body));expect(body,row.mode).toBe(row.body);expect(selected,row.mode).toBe(Number(oracle.selected));expect(selected,row.mode).toBe(row.selected);expect(maintenance,row.mode).toBe(row.maintenance);expect(active,row.mode).toBe(0);
  if(!row.body)expect(error,row.mode).toBe(row.mode==="failure"||row.mode==="selected-failure"||row.mode==="maintenance-close"||row.mode==="recovery-close"||row.mode==="cancelled"?fault:original);
 }}finally{db.close();}
});
