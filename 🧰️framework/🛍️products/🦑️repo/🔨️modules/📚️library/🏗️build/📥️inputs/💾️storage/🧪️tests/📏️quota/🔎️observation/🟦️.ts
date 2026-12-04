import {relative,resolve,join,sep} from "node:path";
import {test,expect} from "bun:test";
import {loadProductFunctionsSyncV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import contract from "../../../🧬️schema/🔣️.json" with {type:"json"};
import schema from "../../../🧬️schema/📏️quota-observation.json" with {type:"json"};
import fixture from "../../../🧫️fixtures/📏️quota-observation.json" with {type:"json"};

test("optional quota refusal observes exact closed DATA without changing capacity admission",()=>{
 const owner=loadProductFunctionsSyncV1(new URL("../../../🟨️.mjs",import.meta.url),["optionalGraphQuotaObservationV1","createBuildGraphOptionalQuotaV1"],{quotaSchema:contract.definitions.OptionalQuota,schema:contract,validateJsonSchemaSubset});
 const actual={observe:owner.optionalGraphQuotaObservationV1,create:owner.createBuildGraphOptionalQuotaV1},ajv=new Ajv({strict:true,allErrors:true}),validate=ajv.compile(schema),stateSchema=contract.definitions.OptionalQuota,validateState=ajv.compile({type:stateSchema.type,additionalProperties:stateSchema.additionalProperties,required:stateSchema.required,properties:stateSchema.properties}),db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const observed=actual.observe(row.input);expect(observed,row.id).toEqual(row.expected);expect(Object.isFrozen(observed),row.id).toBe(true);expect(validate(observed),row.id+JSON.stringify(validate.errors)).toBe(true);expect(validateJsonSchemaSubset(schema,observed),row.id).toEqual([]);expect(validateState(row.input),row.id).toBe(row.expected.schemaValid);
  const sql=db.query("WITH s AS(SELECT ?1 doc),p AS(SELECT doc,json_type(doc)kind,(SELECT count(*) FROM json_each(doc))fields,CASE WHEN json_type(doc,'$.maximumBytes') IN('integer','real') THEN json_extract(doc,'$.maximumBytes') END maximumBytes,CASE WHEN json_type(doc,'$.usedBytes') IN('integer','real') THEN json_extract(doc,'$.usedBytes') END usedBytes,CASE WHEN json_type(doc,'$.availableBytes') IN('integer','real') THEN json_extract(doc,'$.availableBytes') END availableBytes,CASE WHEN json_type(doc,'$.minimumAvailableBytes') IN('integer','real') THEN json_extract(doc,'$.minimumAvailableBytes') END minimumAvailableBytes FROM s),v AS(SELECT *,kind='object' AND fields=4 AND NOT EXISTS(SELECT 1 FROM json_each(doc) WHERE key NOT IN('maximumBytes','usedBytes','availableBytes','minimumAvailableBytes')) AND NOT EXISTS(SELECT 1 FROM json_each(doc) WHERE type<>'integer' OR value<0 OR value>9007199254740991) valid FROM p) SELECT CASE WHEN kind IN('integer','real') THEN 'number' WHEN kind IN('true','false') THEN 'boolean' ELSE kind END kind,CASE WHEN kind='object' THEN fields END fieldCount,valid schemaValid,CASE WHEN valid=1 THEN minimumAvailableBytes<=availableBytes END headroomSatisfied,maximumBytes,usedBytes,availableBytes,minimumAvailableBytes,CASE WHEN valid<>1 THEN 'shape' WHEN usedBytes>maximumBytes THEN 'retained' END reason FROM v").get(JSON.stringify(row.input))as{kind:string;fieldCount:number|null;schemaValid:number;headroomSatisfied:number|null;maximumBytes:number|null;usedBytes:number|null;availableBytes:number|null;minimumAvailableBytes:number|null;reason:string|null};expect({version:1,observed:true,...sql,schemaValid:sql.schemaValid===1,headroomSatisfied:sql.headroomSatisfied===null?null:sql.headroomSatisfied===1},row.id).toEqual(row.expected);
  if(row.expected.reason===null){const quota=actual.create(row.input),reservation=quota.reserve({peakBytes:0,retainedDeltaBytes:0});expect(reservation!==undefined,row.id).toBe(row.expected.headroomSatisfied);reservation?.release();expect(quota.usedBytes,row.id).toBe(row.expected.usedBytes);expect(quota.pendingBytes,row.id).toBe(0);}else{let failure:Error|undefined;try{actual.create(row.input);}catch(error){failure=error as Error;}expect(failure,row.id).toBeInstanceOf(Error);const prefix="Closed optional graph cache quota required: ";expect(failure!.message.startsWith(prefix),row.id).toBe(true);expect(JSON.parse(failure!.message.slice(prefix.length)),row.id).toEqual(row.expected);expect(failure!.message.length,row.id).toBeLessThan(512);}
 }
 const refused=actual.observe(new Proxy({},{get(){throw Error("Refused observation");}}));expect(refused).toEqual({version:1,observed:false});expect(validate(refused)).toBe(true);
 }finally{db.close();}
});


test("a writer can adopt a lower checked durable count without disturbing pending reservations",()=>{
 const owner=loadProductFunctionsSyncV1(new URL("../../../🟨️.mjs",import.meta.url),["optionalGraphQuotaObservationV1","createBuildGraphOptionalQuotaV1"],{quotaSchema:contract.definitions.OptionalQuota,schema:contract,validateJsonSchemaSubset}),row=fixture.adoption,quota=owner.createBuildGraphOptionalQuotaV1({maximumBytes:row.maximumBytes,usedBytes:row.oldUsedBytes,availableBytes:row.availableBytes,minimumAvailableBytes:row.minimumAvailableBytes}),plan={peakBytes:row.peakBytes,retainedDeltaBytes:row.peakBytes},db=new Database(":memory:");
 try{expect(quota.reserve(plan)).toBeUndefined();const oracle=db.query("select ?1+?2<=?3 accepted").get(row.actualBytes,row.peakBytes,row.maximumBytes) as {accepted:number};expect(oracle.accepted).toBe(1);quota.adopt(row.actualBytes,row.availableBytes);const pending=quota.reserve(plan);expect(pending).toBeDefined();expect(()=>quota.adopt(0,row.availableBytes)).toThrow("Clean optional graph quota adoption required");pending.commit();expect(quota.usedBytes).toBe(row.actualBytes+row.peakBytes);expect(()=>quota.adopt(quota.usedBytes+1,row.availableBytes)).toThrow();}finally{db.close();}
});


test("a live writer adopts a clean durable recount before retrying its quota refusal",()=>{
 const row=fixture.adoption;let current:any,writes=0,dirty=false,physical=row.actualBytes;const backing={optionalMinimumAvailableBytes:row.minimumAvailableBytes,observeOptionalPublication:()=>{}};
 const bindings={quotaSchema:contract.definitions.OptionalQuota,schema:contract,validateJsonSchemaSubset,stagings:{getStore:()=>undefined},writers:{getStore:()=>current},backings:{getStore:()=>backing},requireRepositoryBuildGraphObservationPathV1:()=>{},requireRepositoryBuildGraphWriterV1:()=>{},requireNativeStoragePathV1:()=>{},isolatedGraphWriterScopeV1:()=>undefined,isBuildGraphOptionalCachePathV1:()=>true,nativeStatfsSyncV1:()=>({bavail:row.availableBytes,bsize:1}),relative,resolve,join,sep,recordBuildGraphOptionalMemberV1:()=>{}};
 const owner=loadProductFunctionsSyncV1(new URL("../../../🟨️.mjs",import.meta.url),["optionalGraphQuotaObservationV1","createBuildGraphOptionalQuotaV1","withBuildGraphOptionalPublicationsV1"],bindings),quota=owner.createBuildGraphOptionalQuotaV1({maximumBytes:row.maximumBytes,usedBytes:row.oldUsedBytes,availableBytes:row.availableBytes,minimumAvailableBytes:row.minimumAvailableBytes});
 current={workspace:"/graph",store:{root:"/graph"},optionalQuota:quota,ledger:{observe:()=>({usedBytes:physical,dirty}),publish:(_plan:unknown,write:()=>void)=>{writes++;write();return true;}}};const plan={peakBytes:row.peakBytes,retainedDeltaBytes:row.peakBytes};
 expect(owner.withBuildGraphOptionalPublicationsV1(["/graph/inference/np/a"],plan,()=>{})).toBe(true);expect(writes).toBe(1);expect(quota.usedBytes).toBe(row.actualBytes+row.peakBytes);
 current.optionalQuota=owner.createBuildGraphOptionalQuotaV1({maximumBytes:row.maximumBytes,usedBytes:row.oldUsedBytes,availableBytes:row.availableBytes,minimumAvailableBytes:row.minimumAvailableBytes});dirty=true;expect(owner.withBuildGraphOptionalPublicationsV1(["/graph/inference/np/a"],plan,()=>{})).toBe(false);expect(writes).toBe(1);expect(current.optionalQuota.usedBytes).toBe(row.oldUsedBytes);
 current.ledger.observe=()=>{throw Object.assign(Error("busy"),{code:"SQLITE_BUSY"});};const reasons:string[]=[];expect(owner.withBuildGraphOptionalPublicationsV1(["/graph/inference/np/a"],plan,()=>{},(reason:string)=>reasons.push(reason))).toBe(false);expect(reasons).toEqual(["ledger-contention"]);expect(writes).toBe(1);
});

test("pressure recovery recounts stale clean quota even when no leaf was retired",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.relief){
  let recounts=0,current:any;const bindings={resolve,writers:{getStore:()=>current},requireRepositoryBuildGraphWriterV1:()=>{},evictOptionalGraphLruV1:async()=>row.retired,nativeStatfsSyncV1:()=>({bavail:2147483648,bsize:1})};
  const owner=loadProductFunctionsSyncV1(new URL("../../../🟨️.mjs",import.meta.url),["relieveBuildGraphOptionalQuotaV1"],bindings),quota={usedBytes:row.old,rebase(bytes:number){this.usedBytes=bytes;}};
  current={live:true,workspace:resolve("/graph"),store:{root:"/graph"},resource:"writer",namespace:"selection:one",phaseControl:{},optionalQuota:quota,ledger:{recount:()=>{recounts++;return row.recount?{usedBytes:row.actual,dirty:false}:false;},retire:()=>row.actual}};
  const progress=await owner.relieveBuildGraphOptionalQuotaV1("/graph"),expected=db.query("select ?1 and (?2 or ?3 < ?4) as progress, case when ?1 then ?3 else ?4 end as used").get(row.recount?1:0,row.retired?1:0,row.actual,row.old) as {progress:number;used:number};
  expect(progress,row.id).toBe(row.progress);expect(progress,row.id).toBe(expected.progress===1);expect(quota.usedBytes,row.id).toBe(expected.used);expect(recounts,row.id).toBe(1);
 }}finally{db.close();}
});
