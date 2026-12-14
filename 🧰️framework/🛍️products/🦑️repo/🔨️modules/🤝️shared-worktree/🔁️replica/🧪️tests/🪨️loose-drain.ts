import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {deflateSync} from "node:zlib";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import vectors from "./🧫️fixtures/🪨️loose-drain.json" with {type:"json"};
import schema from "../🧷️packgate/🧬️schema/🔣️.json" with {type:"json"};
import {LOOSE_DRAIN_POLICY_V1,createLooseWitnessCacheV1,drainLooseObjectsV1,loadLooseWitnessV1,looseObjectIdV1,loosePublishVerdictV1,looseVerdictV1,looseWitnessV1,localWitnessV1,newLooseDrainBudgetV1,takeLooseDrainV1,type LooseWitnessV1} from "../🧷️packgate/🪨️loose/🟦️.ts";
import {absorbLooseV1,drainLooseStepV1,looseDrainCountsV1,looseWitnessStemsV1} from "../🪨️loose-drain/🟦️.ts";
import {listOriginsV1,readEventsV1} from "../../📒️journal/🟦️.ts";
import {LOOSE_PACK_POLICY_V1,consolidateGitV1,unpackedLooseV1} from "../🧱️consolidate/🟦️.ts";
import {closeReplicaV1,followOnceV1,healGitV1,joinV1,openReplicaV1,publishOnceV1,runV1,seedV1,verifyV1,type ReplicaEventV1,type ReplicaOptionsV1,type ReplicaV1} from "../🟦️.ts";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const policy=LOOSE_DRAIN_POLICY_V1,scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),`loose-drain-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const gitTest=process.platform==="win32"||Bun.spawnSync(["git","--version"]).exitCode!==0?test.skip:test;
const environment={...process.env,GIT_AUTHOR_NAME:"t",GIT_AUTHOR_EMAIL:"t@example.test",GIT_COMMITTER_NAME:"t",GIT_COMMITTER_EMAIL:"t@example.test",GIT_CONFIG_GLOBAL:"/dev/null",GIT_CONFIG_NOSYSTEM:"1"};
const git=(cwd:string,args:readonly string[],stdin?:string):string=>{
 const result=Bun.spawnSync(["git",...args],{cwd,env:environment,stdout:"pipe",stderr:"pipe",...stdin===undefined?{}:{stdin:Buffer.from(stdin)}});
 if(result.exitCode!==0)throw Error(`git ${args.join(" ")}: ${result.stderr.toString()}`);
 return result.stdout.toString();
};
const write=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const looseOf=(root:string):string[]=>{
 const found:string[]=[],objects=join(root,".git","objects");
 for(const prefix of readdirSync(objects))if(/^[0-9a-f]{2}$/u.test(prefix))for(const name of readdirSync(join(objects,prefix)))if(looseObjectIdV1(`.git/objects/${prefix}/${name}`)!==undefined)found.push(prefix+name);
 return found.sort();
};
const loosePath=(oid:string):string=>`.git/objects/${oid.slice(0,2)}/${oid.slice(2)}`;
const rawLoose=(root:string,content:string,level=6):string=>{
 const body=Buffer.from(content),header=Buffer.from(`blob ${body.length}\0`),oid=createHash("sha1").update(header).update(body).digest("hex");
 const file=join(root,...loosePath(oid).split("/"));
 mkdirSync(dirname(file),{recursive:true});rmSync(file,{force:true});writeFileSync(file,deflateSync(Buffer.concat([header,body]),{level}),{mode:0o444});
 return oid;
};
const setOf=(ids:readonly string[]):LooseWitnessV1=>{const held=new Set(ids);return {stems:["pack-test"],objects:held.size,holds:oid=>held.has(oid)};};

test("the shared vectors are valid against the schema and the TypeScript drain decisions agree with every one of them",()=>{
 expect(new Ajv({strict:false}).validate({...schema,$ref:"#/definitions/LooseDrainCases"},vectors)).toBe(true);
 for(const row of vectors.objectIds)expect(looseObjectIdV1(row.path)??null).toBe(row.oid);
 for(const row of vectors.budgets){
  let budget=newLooseDrainBudgetV1(row.start);
  for(const step of row.steps){const next=takeLooseDrainV1(budget,step.now,step.wanted);expect([row.id,step.now,next.taken]).toEqual([row.id,step.now,step.taken]);budget=next.budget;}
 }
 for(const row of vectors.witnesses)expect([row.id,looseWitnessV1(row.facts)]).toEqual([row.id,row.witness]);
 for(const row of vectors.localWitnesses)expect([row.id,localWitnessV1(row.facts)]).toEqual([row.id,row.witness]);
 for(const row of vectors.verdicts)expect([row.id,looseVerdictV1(row.facts)]).toEqual([row.id,row.verdict]);
 for(const row of vectors.publishVerdicts)expect([row.id,loosePublishVerdictV1(row.facts)]).toEqual([row.id,row.verdict]);
 expect(policy.ratePerMinute+policy.burst).toBe(policy.windowBound);
 expect(policy.windowBound).toBeLessThan(196_608);
});

test("no window of one minute ever unlinks more than the declared bound, whatever the cadence, demand and clock steps",()=>{
 let seed=7;
 const next=():number=>{seed=(seed*1_103_515_245+12_345)%2_147_483_648;return seed/2_147_483_648;};
 for(let run=0;run<40;run++){
  let budget=newLooseDrainBudgetV1(0),now=0;
  const taken:[number,number][]=[];
  for(let step=0;step<600;step++){
   now=Math.max(0,now+Math.floor(next()*40_000)-(next()<0.05?20_000:0));
   const result=takeLooseDrainV1(budget,now,next()<0.2?Math.floor(next()*50):100_000);
   budget=result.budget;
   taken.push([budget.at,result.taken]);
  }
  for(const [start] of taken)expect(taken.filter(([at])=>at>=start&&at<start+policy.windowMilliseconds).reduce((sum,[,count])=>sum+count,0)).toBeLessThanOrEqual(policy.windowBound);
 }
});

const python=testPythonV1();
(python===null?test.skip:test)("the independent Python oracle plays the same vectors without a mismatch and stays below the bound",()=>{
 const run=Bun.spawnSync([python!,join(import.meta.dirname,"🪨️loose-drain.py"),join(import.meta.dirname,"🧫️fixtures","🪨️loose-drain.json"),join(import.meta.dirname,"..","🧷️packgate","🧬️schema","🔣️.json")]);
 expect(run.exitCode).toBe(0);
 const report=JSON.parse(run.stdout.toString()) as {mismatches:unknown[];checked:number;peaks:Record<string,number>};
 expect(report.mismatches).toEqual([]);
 expect(report.checked).toBeGreaterThan(200);
 for(const peak of Object.values(report.peaks))expect(peak).toBeLessThanOrEqual(policy.windowBound);
});

(python===null||process.platform==="win32"?test.skip:gitTest)("the witness reads a pack index exactly like git show-index: every listed id is held and no other id is",async()=>{
 const root=temp("index");
 git(root,["init","-q","-b","main"]);
 for(let index=0;index<300;index++)write(root,`f/${index}.txt`,`file ${index}\n`);
 git(root,["add","-A"]);git(root,["commit","-q","-m","many"]);git(root,["repack","-a","-d","-q"]);
 const stem=readdirSync(join(root,".git","objects","pack")).find(name=>name.endsWith(".idx"))!.slice(0,-4);
 const run=Bun.spawnSync([python!,join(import.meta.dirname,"🪨️loose-drain.py"),join(import.meta.dirname,"🧫️fixtures","🪨️loose-drain.json"),join(import.meta.dirname,"..","🧷️packgate","🧬️schema","🔣️.json"),join(root,".git","objects","pack",`${stem}.idx`)]);
 const listed=(JSON.parse(run.stdout.toString()) as {ids:string[]}).ids;
 expect(listed.length).toBeGreaterThan(300);
 const cache=createLooseWitnessCacheV1(),witness=await loadLooseWitnessV1(root,[stem],cache);
 expect(witness.objects).toBe(listed.length);
 for(const oid of listed)expect(witness.holds(oid)).toBe(true);
 const held=new Set(listed);
 for(let index=0;index<2000;index++){const oid=createHash("sha1").update(`absent ${index}`).digest("hex");if(!held.has(oid))expect(witness.holds(oid)).toBe(false);}
 expect(witness.holds("0".repeat(64))).toBe(false);
 expect((await loadLooseWitnessV1(root,[stem,"pack-missing"],cache)).stems).toEqual([stem]);
 expect((await loadLooseWitnessV1(root,[],cache)).objects).toBe(0);
 expect(cache.size).toBe(0);
});

test("one drain step unlinks at most what it was granted, only witnessed idle objects, and the cursor carries the walk on",async()=>{
 const root=temp("drain"),ids:string[]=[];
 for(let index=0;index<400;index++)ids.push(rawLoose(root,`object ${index}\n`));
 write(root,".git/objects/ab/tmp_obj_x","temporary");
 const witnessed=ids.filter((_,index)=>index%4!==0),queued=new Set(witnessed.slice(0,10).map(loosePath)),now=Date.now()+policy.minimumAgeMilliseconds+60_000;
 const drained:string[]=[];
 let cursor=0,steps=0;
 for(;steps<40;steps++){
  const step=await drainLooseObjectsV1(root,{witness:setOf(witnessed),take:37,cursor,now,queued:path=>queued.has(path),drained:path=>drained.push(path)});
  expect(step.drained).toBeLessThanOrEqual(37);
  expect(step.directories).toBeLessThanOrEqual(256);
  cursor=step.cursor;
  if(step.drained===0)break;
 }
 expect(new Set(drained).size).toBe(witnessed.length-queued.size);
 const left=new Set(looseOf(root));
 for(const oid of ids)expect(left.has(oid)).toBe(!witnessed.includes(oid)||queued.has(loosePath(oid)));
 expect(existsSync(join(root,".git","objects","ab","tmp_obj_x"))).toBe(true);
 const young=await drainLooseObjectsV1(root,{witness:setOf(ids),take:1000,cursor:0,now:Date.now(),queued:()=>false});
 expect(young.drained).toBe(0);
 expect((await drainLooseObjectsV1(root,{witness:setOf(ids),take:0,cursor:5,now,queued:()=>false})).directories).toBe(0);
});

type Machine={name:string;options:ReplicaOptionsV1;events:ReplicaEventV1[];replica?:ReplicaV1};
const fast={pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,gitCheckMilliseconds:50,rescueMilliseconds:50,rescueAgeMilliseconds:0,attestMilliseconds:50};
const machine=(name:string,store:string):Machine=>({name,events:[],options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast}});
const open=async(who:Machine):Promise<void>=>{who.replica=await openReplicaV1(who.options,event=>who.events.push(event));};
const shut=async(who:Machine):Promise<void>=>{if(who.replica){await closeReplicaV1(who.replica);who.replica=undefined;}};
async function converge(machines:readonly Machine[],done:()=>boolean,rounds=400):Promise<void>{
 for(let round=0;round<rounds;round++){
  for(const who of machines)await publishOnceV1(who.replica!);
  for(const who of machines)await followOnceV1(who.replica!);
  if(done())return;
  await Bun.sleep(15);
 }
 throw Error("The machines did not converge");
}
async function looseEvents(store:string):Promise<string[]>{
 const found:string[]=[];
 for(const origin of await listOriginsV1(store))for(const event of (await readEventsV1(store,origin,undefined)).events)if(looseObjectIdV1(event.path)!==undefined)found.push(`${origin}:${event.operation}:${event.path}`);
 return found;
}

gitTest("a worker drains the loose objects a kept fleet pack holds, never writes a replicated one the pack holds, publishes no deletion and keeps a sound repository",async()=>{
 const store=temp("store"),server=machine("g1-server",store),worker=machine("g1-m01",store);
 try{
  write(server.options.worktree,".gitignore",fixture.gitignore);
  git(server.options.worktree,["init","-q","-b","main"]);
  for(let index=0;index<60;index++)write(server.options.worktree,`src/${index%6}/${index}.txt`,`source ${index}\n`);
  git(server.options.worktree,["add","-A"]);git(server.options.worktree,["commit","-q","-m","initial"]);
  await seedV1(server.options);await joinV1(worker.options);
  await open(server);await open(worker);
  const head=git(server.options.worktree,["rev-parse","HEAD"]).trim(),loose=looseOf(server.options.worktree);
  expect(loose.length).toBeGreaterThan(60);
  await converge([server,worker],()=>looseOf(worker.options.worktree).length>=loose.length);
  expect(await looseWitnessStemsV1(worker.replica!)).toEqual([]);
  expect(await drainLooseStepV1(worker.replica!,Date.now())).toBeUndefined();
  await shut(server);await shut(worker);
  const controller=new AbortController(),runs=[runV1(server.options,controller.signal,()=>{}),runV1(worker.options,controller.signal,()=>{})];
  let result;
  try{
   expect((await consolidateGitV1({worktree:server.options.worktree,apply:true,storeRoot:store,needBytes:1,space:async()=>undefined})).outcome).toBe("nothing");
   result=await consolidateGitV1({worktree:server.options.worktree,apply:true,storeRoot:store,waitMilliseconds:60_000,pollMilliseconds:100,needBytes:1,space:async()=>undefined,loosePolicy:{...LOOSE_PACK_POLICY_V1,minimumObjects:1}});
   for(let round=0;round<400&&!existsSync(join(worker.options.worktree,".git","objects","pack",`${result.pack}.keep`));round++)await Bun.sleep(50);
  }finally{controller.abort();await Promise.all(runs.map(run=>run.catch(()=>{})));}
  expect(result?.outcome).toBe("packed");
  expect(result?.objects).toBe(loose.length);
  expect(result?.retired).toBe(0);
  expect((await unpackedLooseV1(server.options.worktree)).ids).toEqual([]);
  await open(server);await open(worker);
  await converge([server,worker],()=>true,3);
  expect(await looseWitnessStemsV1(worker.replica!)).toEqual([result!.pack!]);
  expect(await looseWitnessStemsV1(server.replica!)).toEqual([result!.pack!]);
  const late=Date.now()+policy.minimumAgeMilliseconds+60_000;
  let now=late,drained=0;
  for(let step=0;step<200&&looseOf(worker.options.worktree).length>0;step++,now+=policy.stepMilliseconds){
   const done=await drainLooseStepV1(worker.replica!,now);
   expect(done!.drained).toBeLessThanOrEqual(Math.ceil(policy.ratePerMinute*policy.stepMilliseconds/policy.windowMilliseconds));
   drained+=done!.drained;
  }
  expect(looseOf(worker.options.worktree)).toEqual([]);
  expect(drained).toBeGreaterThanOrEqual(loose.length);
  expect(looseDrainCountsV1(worker.replica!).drained).toBe(drained);
  git(worker.options.worktree,["fsck","--full"]);
  expect(git(worker.options.worktree,["cat-file","-t",head]).trim()).toBe("commit");
  await converge([server,worker],()=>true,3);
  expect(await healGitV1(worker.replica!)).toBe(0);
  expect(looseOf(worker.options.worktree)).toEqual([]);
  expect((await looseEvents(store)).filter(event=>event.includes(":delete:"))).toEqual([]);
  const blob=loose.find(oid=>git(server.options.worktree,["cat-file","-t",oid]).trim()==="blob")!,before=looseDrainCountsV1(worker.replica!).absorbed;
  const puts=async():Promise<number>=>(await looseEvents(store)).filter(event=>event.endsWith(`:put:${loosePath(blob)}`)).length,putsBefore=await puts();
  expect(rawLoose(server.options.worktree,git(server.options.worktree,["cat-file","-p",blob]),0)).toBe(blob);
  await converge([server,worker],()=>true,5);
  expect(await puts(),"an object the kept pack of the server holds is never published again, whatever its bytes").toBe(putsBefore);
  expect(looseDrainCountsV1(worker.replica!).absorbed).toBe(before);
  expect(existsSync(join(worker.options.worktree,...loosePath(blob).split("/")))).toBe(false);
  const id=worker.replica!.book.find(loosePath(blob))!;
  expect(worker.replica!.files.operationAt(id)).toBe("delete");
  expect(worker.replica!.files.sameHlcAs(worker.replica!.manifest,id)).toBe(true);
  expect(await absorbLooseV1(worker.replica!,loosePath(blob))).toBe(true);
  expect(await absorbLooseV1(worker.replica!,loosePath(createHash("sha1").update("never written").digest("hex")))).toBe(false);
  await shut(worker);
  const report=await verifyV1(worker.options);
  expect(report.drift.filter(item=>looseObjectIdV1(item.path)!==undefined)).toEqual([]);
  await open(worker);
  expect(await healGitV1(worker.replica!)).toBe(0);
  expect((await looseEvents(store)).filter(event=>event.includes(":delete:"))).toEqual([]);
  expect(rawLoose(worker.options.worktree,git(server.options.worktree,["cat-file","-p",blob]),0)).toBe(blob);
  const afterRestart=await puts(),again=await publishOnceV1(worker.replica!,undefined,[loosePath(blob)]);
  expect(again.published,"the restart gave the absorbed object no live head: the file that is again on disk is still not news").toBe(0);
  expect(await puts()).toBe(afterRestart);
  git(worker.options.worktree,["fsck","--full"]);
 }finally{await shut(server);await shut(worker);}
},240_000);
