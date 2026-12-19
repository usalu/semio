import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";
import {acquireResourceLease} from "@semio-tech/process/leases";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {withProductProducerLifetimeV1,withProductRetirementExclusionV1} from "../🟦️.ts";
import fixture from "./exclusion-order.json" with {type:"json"};

declareBuildTestEnvelopeV1({owner:"product-producer-lifetime",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});

test("producer lifetime excludes replacement without holding the image lock across children",()=>withBuildTestInvocationV1(async original=>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"product-lifetime-")),control=createIssuedResourceControlV1(original,"test:product-lifetime",30000),events:string[]=[],image="native-fixed-image:"+join(root,"products"),gate="product-producer:"+join(root,"products"),db=new Database(":memory:");
 let release!:()=>void,entered!:()=>void;const ready=new Promise<void>(done=>{entered=done;}),hold=new Promise<void>(done=>{release=done;});
 const store=async<T>(body:()=>Promise<T>)=>{const lease=await acquireResourceLease({directory:root,resource:image,mode:"shared",signal:control.signal,control});try{return await body();}finally{lease.release();}};
 try{
  const producer=withProductProducerLifetimeV1({directory:root,resource:gate,control},store,async()=>{events.push("producer-enter");entered();await hold;events.push("producer-close");});
  await ready;
  const busy=await withProductRetirementExclusionV1({directory:root,resource:gate,control},async()=>{throw Error("replacement escaped");});expect(busy.acquired).toBe(false);events.push("retirement-busy");
  await store(async()=>{events.push("child-open");});release();await producer;
  const result=await withProductRetirementExclusionV1({directory:root,resource:gate,control},async()=>{const lease=await acquireResourceLease({directory:root,resource:image,mode:"exclusive",signal:control.signal,control,timeoutMs:0});try{events.push("retirement-run");return 7;}finally{lease.release();}});expect(result).toEqual({acquired:true,value:7});
  db.exec("create table observed(ordinal integer primary key,event text)");for(const [index,event] of events.entries())db.query("insert into observed values(?,?)").run(index,event);expect((db.query("select event from observed order by ordinal").all() as {event:string}[]).map(row=>row.event)).toEqual(fixture.expected);
 }finally{release();db.close();await rm(root,{recursive:true,force:true});}
}),30000);

test("a producer releases its image reader while replacement owns the gate",()=>withBuildTestInvocationV1(async original=>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"product-gate-")),control=createIssuedResourceControlV1(original,"test:product-gate",30000),image="native-fixed-image:"+join(root,"products"),resource="product-producer:"+join(root,"products");
 let release!:()=>void,entered!:()=>void,released!:()=>void;const ready=new Promise<void>(done=>{entered=done;}),hold=new Promise<void>(done=>{release=done;}),readerReleased=new Promise<void>(done=>{released=done;});let attempts=0,produced=false;
 const store=async<T>(body:()=>Promise<T>)=>{const lease=await acquireResourceLease({directory:root,resource:image,mode:"shared",signal:control.signal,control});try{attempts++;return await body();}finally{lease.release();released();}};
 try{
  const retirement=withProductRetirementExclusionV1({directory:root,resource,control},async()=>{entered();await hold;const lease=await acquireResourceLease({directory:root,resource:image,mode:"exclusive",signal:control.signal,control,timeoutMs:0});lease.release();});
  await ready;const producer=withProductProducerLifetimeV1({directory:root,resource,control},store,async()=>{produced=true;});
  await readerReleased;expect(attempts).toBeGreaterThan(0);expect(produced).toBe(false);release();expect((await retirement).acquired).toBe(true);await producer;expect(produced).toBe(true);
 }finally{release();await rm(root,{recursive:true,force:true});}
}),30000);

test("a failed store settlement releases the producer claim",()=>withBuildTestInvocationV1(async original=>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"product-settlement-")),control=createIssuedResourceControlV1(original,"test:product-settlement",30000),resource="product-producer:"+join(root,"products"),failure=Error("store settlement failed");
 try{
  await expect(withProductProducerLifetimeV1({directory:root,resource,control},async body=>{await body();throw failure;},async()=>{})).rejects.toBe(failure);
  expect((await withProductRetirementExclusionV1({directory:root,resource,control},async()=>7))).toEqual({acquired:true,value:7});
 }finally{await rm(root,{recursive:true,force:true});}
}),30000);
