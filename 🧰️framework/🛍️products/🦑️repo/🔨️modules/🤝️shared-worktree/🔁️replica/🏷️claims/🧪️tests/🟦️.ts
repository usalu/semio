/** 🏷️ Contract: the replica says a `claimed` event for every published or applied path another live agent claimed (language-agnostic cases, checked against an independent Python oracle): a published change meets the claims of other machines, an applied change meets the claims of this machine, claims are read at most once per refresh interval, and the notices are capped and counted.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{storeGateV1}from"../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import{appendClaimEventV1,claimDirectoriesV1}from"../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import{REPLICA_CLAIMS_POLICY_V1 as policy,createReplicaClaimNotifierV1,createReplicaLiveClaimsCacheV1,replicaLiveClaimsAsyncV1,replicaClaimNoticeTextV1,replicaClaimNoticesV1,replicaLiveClaimsV1,type ReplicaClaimEventV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

const NOW=1000000000000;
const scratch=():string=>mkdtempSync(join(tmpdir(),"replica-claims-"));
const claim=(store:string,origin:string,agent:string,path:string,atMs:number,id:string):void=>{expect(appendClaimEventV1(join(store,"v1","origins",origin,"claims"),{version:1,id,kind:"claimed",agent,path,atMs})).toBeDefined();};

test("the fixture satisfies the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every case reports exactly the notices and the count of the fixture",()=>{
 for(const row of fixture.cases){
  const found=replicaClaimNoticesV1({direction:row.direction as "applied"|"published",ownOrigin:row.ownOrigin,claims:row.claims,paths:row.paths,...row.maximum===undefined?{}:{maximum:row.maximum}});
  expect(found.notices,row.id).toEqual(row.notices);
  expect(found.more,row.id).toBe(row.more??0);
 }
});

test("the independent Python oracle reports the same notices",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.stdout).toContain(" 0 mismatches");expect(result.status).toBe(0);
});

test("a live claim is attributed to the origin of its newest event and a claim of the first claimer wins",async()=>{
 const store=scratch();await storeGateV1.settle(store);
 try{
  claim(store,"m2","H2","a.ts",NOW,"00000001");claim(store,"m1","H1","a.ts",NOW+1000,"00000002");claim(store,"m1","H1","b.ts",NOW+2000,"00000003");
  const directories=claimDirectoriesV1({root:store,environment:{SEMIO_FLEET_STORE_ROOT:store},origin:"m1"}).read;
  expect(replicaLiveClaimsV1(directories,NOW+5000)).toEqual([{origin:"m2",agent:"H2",path:"a.ts"},{origin:"m1",agent:"H1",path:"b.ts"}]);
  expect(replicaLiveClaimsV1(directories,NOW+policy.refreshMilliseconds*1000)).toEqual([]);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("the notifier says one claimed event per path in both languages and reads the claims once per interval",async()=>{
 const store=scratch(),said:ReplicaClaimEventV1[]=[];await storeGateV1.settle(store);
 try{
  claim(store,"m2","H2","src/a.ts",NOW-1000,"00000001");claim(store,"m1","H1","own/",NOW-1000,"00000002");
  let clock=NOW;
  const notifier=createReplicaClaimNotifierV1({worktree:store,storeRoot:store,originId:"m1",now:()=>clock,say:event=>said.push(event)});
  await notifier.prime();
  expect(notifier.note("published",["src/a.ts","src/b.ts"])).toBe(1);
  expect(said).toHaveLength(1);
  const first=said[0]!;
  expect(first).toMatchObject({event:"claimed",path:"src/a.ts",reason:"published",winner:"H2",origin:"m2"});
  expect((first as{message:string}).message).toBe(replicaClaimNoticeTextV1("published",{path:"src/a.ts",holder:"H2",heldPath:"src/a.ts",origin:"m2"}));
  expect((first as{message:string}).message).toContain(" / ");expect((first as{message:string}).message).toContain("beansprucht");
  expect(notifier.note("applied",["src/a.ts"])).toBe(0);
  expect(notifier.note("applied",["own/x.ts"])).toBe(1);
  claim(store,"m2","H2","late.ts",NOW,"00000003");
  expect(notifier.note("published",["late.ts"])).toBe(0);
  clock+=policy.refreshMilliseconds;
  notifier.note("published",[]);expect(notifier.note("published",["late.ts"])).toBe(0);
  await notifier.prime();
  expect(notifier.note("published",["late.ts"])).toBe(1);
  expect(notifier.note("published",[])).toBe(0);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("a batch with more claimed paths than the cap names the cap and counts the rest in one event; a store without claims says nothing",async()=>{
 const store=scratch(),said:ReplicaClaimEventV1[]=[];await storeGateV1.settle(store);
 try{
  const quiet=createReplicaClaimNotifierV1({worktree:store,storeRoot:join(store,"missing"),originId:"m1",say:event=>said.push(event)});
  expect(quiet.note("published",["a.ts"])).toBe(0);expect(said).toEqual([]);
  claim(store,"m2","H2","d/",NOW-1000,"00000001");
  const notifier=createReplicaClaimNotifierV1({worktree:store,storeRoot:store,originId:"m1",now:()=>NOW,say:event=>said.push(event)});
  const paths=Array.from({length:policy.maximumNotices+3},(_,index)=>`d/f${index}.ts`);
  await notifier.prime();
  expect(notifier.note("published",paths)).toBe(paths.length);
  expect(said).toHaveLength(policy.maximumNotices+1);
  expect(said.at(-1)).toMatchObject({event:"claimed",reason:"more",count:3});
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("the asynchronous live claims equal the synchronous ones, skip hidden AppleDouble files and read each file once",async()=>{
 const store=scratch();await storeGateV1.settle(store);
 try{
  claim(store,"m2","H2","src/a.ts",NOW-1000,"00000001");claim(store,"m1","H1","own/",NOW-1000,"00000002");
  const directories=[join(store,"v1","origins","m1","claims"),join(store,"v1","origins","m2","claims")];
  writeFileSync(join(directories[1]!,"._0000000000001-H2-00000009.json"),"\u0000garbage");
  const known=new Map();
  const asynchronous=await replicaLiveClaimsAsyncV1(directories,NOW,known);
  expect(asynchronous).toEqual(replicaLiveClaimsV1(directories,NOW));
  expect(known.size).toBe(2);
  rmSync(join(directories[0]!),{recursive:true,force:true});
  expect((await replicaLiveClaimsAsyncV1(directories,NOW,known)).map(row=>row.path)).toEqual(["src/a.ts"]);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("a slow claims read never blocks the notifier, reads once per interval and the first batch sees none",async()=>{
 let release:()=>void=()=>{},reads=0;
 const gate=new Promise<void>(resolve=>{release=resolve;}),said:ReplicaClaimEventV1[]=[];let clock=NOW;
 const cache=createReplicaLiveClaimsCacheV1({worktree:"w",storeRoot:"s",originId:"m1",now:()=>clock,read:async()=>{reads++;await gate;return[{origin:"m2",agent:"H2",path:"a.ts"}];}});
 const started=performance.now();
 cache.refresh();cache.refresh();
 expect(performance.now()-started).toBeLessThan(50);
 expect(cache.current()).toEqual([]);expect(reads).toBe(1);
 release();await cache.settled();
 expect(cache.current()).toHaveLength(1);
 cache.refresh();expect(reads).toBe(1);
 clock+=policy.refreshMilliseconds;cache.refresh();await cache.settled();expect(reads).toBe(2);
 expect(said).toEqual([]);
});
