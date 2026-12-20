/** 👀️ Contract: a local edit that the replica did not publish and that differs from the winner of its manifest is watched for the bound of the policy and then logged once as a line of `.cache/f/unpublished-edits.jsonl` with its digest, the winner and the origin of the winner; a file that holds the winner or that was written before it is never logged, and a file written again restarts the watch (twin of `a_newer_local_edit_that_stays_unpublished_beyond_the_bound...` of the Rust engine).
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `UnpublishedEditPolicy` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {UNPUBLISHED_EDIT_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,watchUnpublishedV1,type PublishResultV1,type ReplicaV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-unpublished-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const path="🎣️tiers/🩹️edit.patch",sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const result=(retry:readonly string[],scanned=1):PublishResultV1=>({scanned,published:0,deleted:0,touched:0,bytes:0,retry});

async function world(){
 const store=temp("store"),clock={now:Date.now()},roots={a:temp("a"),b:temp("b")};
 const open=(worktree:string,originId:string):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,moduleHold:{enabled:false},originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},()=>{});
 const a=await open(roots.a,"a"),b=await open(roots.b,"b");
 const write=(worktree:string,text:string,stampMs:number):void=>{const file=join(worktree,path);mkdirSync(join(worktree,"🎣️tiers"),{recursive:true});writeFileSync(file,text);utimesSync(file,stampMs/1000,stampMs/1000);};
 const log=():string[]=>{try{return readFileSync(join(roots.b,...UNPUBLISHED_EDIT_POLICY_V1.logPath.split("/")),"utf8").split("\n").filter(line=>line!=="");}catch{return [];}};
 return {a,b,roots,clock,write,log,close:async()=>{await closeReplicaV1(a);await closeReplicaV1(b);}};
}

test("a newer local edit that stays unpublished for the bound is logged once with the winner it differs from, and an edit that equals the winner is not",async()=>{
 const {a,b,roots,clock,write,log,close}=await world(),bound=UNPUBLISHED_EDIT_POLICY_V1.boundMilliseconds;
 try{
  write(roots.a,"head\n",clock.now);await publishOnceV1(a);await followOnceV1(b);
  expect(readFileSync(join(roots.b,path),"utf8")).toBe("head\n");
  clock.now+=1000;write(roots.b,"a newer local edit\n",clock.now+5000);
  await watchUnpublishedV1(b,[path],result([path]));
  clock.now+=bound-1;await watchUnpublishedV1(b,[path],result([path]));
  expect(log()).toEqual([]);
  clock.now+=1;await watchUnpublishedV1(b,[path],result([path]));
  const rows=log().map(line=>JSON.parse(line) as {path:string;reason:string;local:{sha256:string};winner:{sha256:string;origin:string};sinceMs:number;atMs:number});
  expect(rows).toHaveLength(1);
  expect(rows[0]).toMatchObject({path,reason:"held-back",local:{sha256:sha("a newer local edit\n")},winner:{sha256:sha("head\n"),origin:"a"}});
  expect(rows[0]!.atMs-rows[0]!.sinceMs).toBe(bound);
  await watchUnpublishedV1(b,[path],result([path]));
  expect(log()).toHaveLength(1);
  clock.now+=UNPUBLISHED_EDIT_POLICY_V1.repeatMilliseconds;await watchUnpublishedV1(b,[path],result([path]));
  expect(log()).toHaveLength(2);
  write(roots.b,"head\n",clock.now+9000);
  await watchUnpublishedV1(b,[path],result([path]));
  clock.now+=bound;await watchUnpublishedV1(b,[path],result([path]));
  expect(log()).toHaveLength(2);
 }finally{await close();}
},120_000);

test("a file older than the winner and a path that was published are never logged, a turn that scanned nothing watches every path",async()=>{
 const {a,b,roots,clock,write,log,close}=await world(),bound=UNPUBLISHED_EDIT_POLICY_V1.boundMilliseconds;
 try{
  write(roots.a,"head\n",clock.now);await publishOnceV1(a);await followOnceV1(b);
  write(roots.b,"an older copy\n",clock.now-3_600_000);
  await watchUnpublishedV1(b,[path],result([path]));
  clock.now+=bound*2;await watchUnpublishedV1(b,[path],result([path]));
  expect(log()).toEqual([]);
  write(roots.b,"a newer edit\n",clock.now+5000);
  await watchUnpublishedV1(b,[path],result([]));
  clock.now+=bound*2;await watchUnpublishedV1(b,[path],result([]));
  expect(log()).toEqual([]);
  await watchUnpublishedV1(b,[path],result([],0));
  clock.now+=bound;await watchUnpublishedV1(b,[path],result([],0));
  expect(JSON.parse(log()[0]!)).toMatchObject({path,reason:"held-back",local:{sha256:sha("a newer edit\n")}});
 }finally{await close();}
},120_000);
