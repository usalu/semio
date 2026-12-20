/** 🚪️ Contract: an applying replica holds back the events of an origin whose attestation carries a publish level below the floor of the fleet, raises a `publish-held` finding, keeps every other origin applying, and applies the origin again once it attests the floor; an origin without attestation or with an unreadable one is never held.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `PublishFloorPolicy` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PUBLISH_FLOOR_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-gate-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const path="🎣️tiers/🟦️.ts";

async function world(){
 const store=temp("store"),clock={now:Date.now()},events:ReplicaEventV1[]=[],roots={old:temp("old"),fresh:temp("fresh"),apply:temp("apply")};
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const old=await open(roots.old,"old"),fresh=await open(roots.fresh,"fresh"),apply=await open(roots.apply,"apply",event=>events.push(event));
 const attest=(origin:string,body:Record<string,unknown>|"missing"|"torn"):void=>{
  const directory=join(store,"v1","origins",origin),file=join(directory,"attest.json");
  mkdirSync(directory,{recursive:true});
  if(body==="missing")rmSync(file,{force:true});else writeFileSync(file,body==="torn"?"{\"originId\":":JSON.stringify({originId:origin,...body}));
 };
 const write=(worktree:string,name:string,text:string):void=>{mkdirSync(join(worktree,"🎣️tiers"),{recursive:true});writeFileSync(join(worktree,name),text);clock.now+=1;};
 const settle=async():Promise<void>=>{await publishOnceV1(old);await publishOnceV1(fresh);await followOnceV1(apply);};
 const wait=():void=>{clock.now+=PUBLISH_FLOOR_POLICY_V1.checkSeconds*1000+1;};
 return {old,fresh,apply,roots,events,attest,write,settle,wait,close:async()=>{await closeReplicaV1(old);await closeReplicaV1(fresh);await closeReplicaV1(apply);}};
}

test("an origin that attests no publish level is held and reported, another that attests the floor is applied, and the held one applies again once it attests the floor",async()=>{
 const {roots,events,attest,write,settle,wait,apply,close}=await world();
 try{
  attest("old",{});attest("fresh",{publishCode:PUBLISH_FLOOR_POLICY_V1.minimumPublishCode});
  write(roots.old,path,"stale content\n");write(roots.fresh,"🎣️tiers/🦀️.rs","current content\n");
  await settle();
  expect(readFileSync(join(roots.apply,path),"utf8")).toBe("stale content\n");
  expect(readFileSync(join(roots.apply,"🎣️tiers/🦀️.rs"),"utf8")).toBe("current content\n");
  const finding=events.find(event=>event.event==="publish-held");
  expect(finding?.origin).toBe("old");
  expect(finding?.message).toContain("publish level 0");
  expect(finding?.message).toContain("genuine puts are released");
  attest("old",{publishCode:PUBLISH_FLOOR_POLICY_V1.minimumPublishCode});wait();
  write(roots.old,path,"stale content, edited by the new build\n");
  await settle();
  expect(readFileSync(join(roots.apply,path),"utf8")).toBe("stale content, edited by the new build\n");
  expect(apply.files.has(path)).toBe(true);
 }finally{await close();}
},120_000);

test("an origin without attestation and one with an unreadable attestation are never held",async()=>{
 const {roots,attest,write,settle,apply,close}=await world();
 try{
  attest("old","missing");attest("fresh","torn");
  write(roots.old,path,"no attestation\n");write(roots.fresh,"🎣️tiers/🦀️.rs","torn attestation\n");
  await settle();
  expect(readFileSync(join(roots.apply,path),"utf8")).toBe("no attestation\n");
  expect(readFileSync(join(roots.apply,"🎣️tiers/🦀️.rs"),"utf8")).toBe("torn attestation\n");
  expect(apply.files.size).toBeGreaterThan(1);
 }finally{await close();}
},120_000);

test("the verdict of an origin is read at most once per check interval",async()=>{
 const {roots,attest,write,settle,wait,close}=await world();
 try{
  attest("old",{publishCode:PUBLISH_FLOOR_POLICY_V1.minimumPublishCode});
  write(roots.old,path,"first\n");await settle();
  attest("old",{});
  write(roots.old,path,"second, inside the interval\n");await settle();
  expect(readFileSync(join(roots.apply,path),"utf8")).toBe("second, inside the interval\n");
  wait();
  write(roots.old,path,"first\n");await settle();
  expect(readFileSync(join(roots.apply,path),"utf8")).toBe("second, inside the interval\n");
 }finally{await close();}
},120_000);

test("a held origin that continues an own line containing the head is applied, one on a base that overwrites another writer stays held",async()=>{
 const store=temp("line-store"),tree=temp("line-tree"),blobs=temp("line-blobs"),now=Date.now(),file="🎣️tiers/🧬️line.md";
 const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
 const put=async(origin:string,text:string,offset:number,base:string|null):Promise<void>=>{
  const source=join(blobs,sha(text));writeFileSync(source,text);await writeBlobV1(store,origin,sha(text),source);
  await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path:file,sha256:sha(text),bytes:text.length,executable:false,base}]);
 };
 const attest=(origin:string,body:Record<string,unknown>):void=>{const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),JSON.stringify({originId:origin,...body}));};
 attest("old",{});attest("good",{publishCode:PUBLISH_FLOOR_POLICY_V1.minimumPublishCode});
 const apply=await openReplicaV1({worktree:tree,storeRoot:store,moduleHold:{enabled:false},originId:"apply",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},()=>{});
 const head=():string|undefined=>apply.manifest.get(file)?.sha256;
 try{
  await put("old","a\n",-9000,null);await put("old","b\n",-8000,sha("a\n"));await followOnceV1(apply);
  expect(head()).toBe(sha("b\n"));
  await put("good","c\n",-7000,sha("b\n"));await followOnceV1(apply);
  expect(head()).toBe(sha("c\n"));
  await put("old","d\n",-6000,sha("b\n"));await put("old","e\n",-5000,sha("d\n"));await followOnceV1(apply);
  expect(head()).toBe(sha("c\n"));
  expect(readFileSync(join(tree,file),"utf8")).toBe("c\n");
  await put("good","b\n",-4000,sha("e\n"));await followOnceV1(apply);
  expect(head()).toBe(sha("b\n"));
  await put("old","f\n",-3000,sha("e\n"));await followOnceV1(apply);
  expect(head()).toBe(sha("f\n"));
  expect(readFileSync(join(tree,file),"utf8")).toBe("f\n");
 }finally{await closeReplicaV1(apply);}
},120_000);

test("a chain of puts of a held origin read in one batch is released link by link, as when the links are read one by one",async()=>{
 const store=temp("chain-store"),blobs=temp("chain-blobs"),now=Date.now(),file="🎣️tiers/🔗️chain.patch";
 const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
 const put=async(origin:string,text:string,offset:number,base:string|null):Promise<void>=>{
  const source=join(blobs,sha(text));writeFileSync(source,text);await writeBlobV1(store,origin,sha(text),source);
  await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path:file,sha256:sha(text),bytes:text.length,executable:false,base}]);
 };
 const attest=(origin:string,body:Record<string,unknown>):void=>{const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),JSON.stringify({originId:origin,...body}));};
 attest("old",{});attest("good",{publishCode:PUBLISH_FLOOR_POLICY_V1.minimumPublishCode});
 const open=(label:string)=>openReplicaV1({worktree:temp(label),storeRoot:store,moduleHold:{enabled:false},originId:label,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000},()=>{});
 const together=await open("together"),apart=await open("apart");
 const head=(replica:ReplicaV1):string|undefined=>replica.manifest.get(file)?.sha256;
 try{
  await put("good","first\n",-9000,null);await followOnceV1(together);await followOnceV1(apart);
  expect(head(together)).toBe(sha("first\n"));
  const links=["second\n","third\n","fourth\n"];
  let base="first\n";
  for(const [index,text] of links.entries()){await put("old",text,-8000+index*1000,sha(base));base=text;await followOnceV1(apart);}
  await followOnceV1(together);
  expect(head(apart)).toBe(sha("fourth\n"));
  expect(head(together)).toBe(sha("fourth\n"));
 }finally{await closeReplicaV1(together);await closeReplicaV1(apart);}
},120_000);
