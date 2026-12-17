/** ⏱️ Contract: no command waits behind a promotion for more than a short, policy-defined bound, and what it runs is always a sound sealed snapshot. A waiter adopts any promoted snapshot whose capture began after the waiter began (the tree may have drifted since: 50 editors never stop), a command that is not demanding runs the newest sound stored snapshot once its bound is spent and says so in both languages with its age and digest, a demanding command (`current`, staged) is refused at its own longer bound; the bounds are in the policy schema. The decision functions are checked against an independent SQL model, the whole protocol against a simulated clock and scheduler under continuous and random edits, and the real promotion against an injected clock.
 * @see ../../📤️promotion/🟦️.ts `promotionAdoptsV1`, `promotionWaitVerdictV1`, `withPromotionLockV1` */
import{afterAll,expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{mkdirSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import policyData from"../../🔣️.json"with{type:"json"};
import{promotionAdoptsV1,promotionWaitVerdictV1,resolveSealedImplementationV1,withPromotionLockV1}from"../../📤️promotion/🟦️.ts";
import{partitionRetryAllowedV1}from"../../🚦️trampoline/🟦️.ts";
import{readSealedReceiptV1,sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=()=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);return root;};
const lock=sealedPolicyV1.lock,poll=lock.pollMilliseconds;

test("the lock policy bounds every wait in seconds: the schema closes the bounds, the shipped values are ordered",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(policyData),JSON.stringify(validate.errors)).toBe(true);
 expect(lock.followerMaximumMilliseconds).toBeLessThanOrEqual(60_000);
 expect(lock.currentMaximumMilliseconds).toBeGreaterThanOrEqual(lock.followerMaximumMilliseconds);
 expect(lock.currentMaximumMilliseconds).toBeLessThanOrEqual(120_000);
 for(const bad of[{followerMaximumMilliseconds:60_001},{currentMaximumMilliseconds:120_001},{followerMaximumMilliseconds:999},{waitMaximumMilliseconds:90_000}])expect(validate({...policyData,lock:{...policyData.lock,...bad}}),JSON.stringify(bad)).toBe(false);
 const{followerMaximumMilliseconds:_follower,...withoutFollower}=policyData.lock,{currentMaximumMilliseconds:_current,...withoutCurrent}=policyData.lock;
 expect(validate({...policyData,lock:withoutFollower})).toBe(false);expect(validate({...policyData,lock:withoutCurrent})).toBe(false);
 for(const key of["waiting","driftedServed"] as const){expect(policyData.texts[key].en).toContain("promotion-in-flight");expect(policyData.texts[key].de).toContain("promotion-in-flight");}
 for(const placeholder of["{digest}","{age}","{pid}","{seconds}"])expect(policyData.texts.driftedServed.en).toContain(placeholder);
 for(const placeholder of["{digest}","{age}","{pid}","{seconds}"])expect(policyData.texts.driftedServed.de).toContain(placeholder);
});

test("the wait verdict and the adoption rule equal an independent SQL model over the whole grid",()=>{
 const db=new Database(":memory:"),f=lock.followerMaximumMilliseconds,c=lock.currentMaximumMilliseconds;
 const verdictModel=db.query("select case when ?1>case when ?2 then ?3 else ?4 end then 'fallback' when ?1>?4 and not ?5 then 'fallback' else 'wait' end");
 const adoptModel=db.query("select ?1 or coalesce(?2,-1)>=?3");
 let rows=0;
 for(const waited of[0,1,poll,f-1,f,f+1,c-1,c,c+1,lock.leaderMaximumMilliseconds])for(const demanding of[false,true])for(const leaderLives of[false,true]){
  const expected=(verdictModel.get(waited,demanding?1:0,c,f,leaderLives?1:0) as Record<string,string>);
  expect(promotionWaitVerdictV1({waitedMilliseconds:waited,demanding,leaderLives},sealedPolicyV1),JSON.stringify({waited,demanding,leaderLives})).toBe(Object.values(expected)[0] as "wait"|"fallback");rows++;
 }
 for(const isFresh of[false,true])for(const captured of[undefined,99,100,101])for(const started of[100]){
  const expected=Object.values(adoptModel.get(isFresh?1:0,captured??null,started) as Record<string,number>)[0]===1;
  expect(promotionAdoptsV1({fresh:isFresh,capturedAtMs:captured,startedAtMs:started}),JSON.stringify({isFresh,captured})).toBe(expected);rows++;
 }
 expect(rows).toBe(10*2*2+2*4);
});

function mulberry32(seed:number){let state=seed>>>0;return()=>{state=(state+0x6D2B79F5)>>>0;let value=Math.imul(state^(state>>>15),1|state);value=(value+Math.imul(value^(value>>>7),61|value))^value;return((value^(value>>>14))>>>0)/4294967296;};}
type Outcome={kind:"served"|"fallback"|"refused"|"led";waited:number;demanding:boolean;adoptedCaptureAfterArrival:boolean};
interface Rules{readonly adopts:typeof promotionAdoptsV1;readonly verdict:typeof promotionWaitVerdictV1}
const shipped:Rules={adopts:promotionAdoptsV1,verdict:promotionWaitVerdictV1};
const freshOnly:Rules={adopts:input=>input.fresh,verdict:input=>input.waitedMilliseconds>sealedPolicyV1.lock.leaderMaximumMilliseconds?"fallback":"wait"};

function simulate(seed:number,editEveryTick:boolean,rules:Rules):readonly Outcome[]{
 const random=mulberry32(seed),horizon=1_200_000,commands=Array.from({length:60},()=>({arrival:Math.floor(random()*horizon/poll)*poll,demanding:random()<0.2,outcome:undefined as Outcome|undefined}));
 const editAt=new Set<number>();if(!editEveryTick)for(let index=0,count=Math.floor(random()*2000);index<count;index++)editAt.add(Math.floor(random()*horizon*1.5/poll)*poll);
 let treeVersion=0,pointer:{version:number;capturedAt:number}={version:-1,capturedAt:-1},leader:{endsAt:number;capturedAt:number;version:number;owner:number}|undefined;
 for(let now=0;now<horizon*1.5;now+=poll){
  if(editEveryTick||editAt.has(now))treeVersion++;
  if(leader&&now>=leader.endsAt){pointer={version:leader.version,capturedAt:leader.capturedAt};const owner=commands[leader.owner]!;owner.outcome={kind:"led",waited:owner.outcome?.waited??0,demanding:owner.demanding,adoptedCaptureAfterArrival:leader.capturedAt>=owner.arrival};leader=undefined;}
  const order=commands.map((command,index)=>index).filter(index=>commands[index]!.arrival<=now&&commands[index]!.outcome===undefined).sort(()=>random()-0.5);
  for(const index of order){
   const command=commands[index]!,waited=now-command.arrival,capturedAtMs=pointer.capturedAt>=0?pointer.capturedAt:undefined;
   if(rules.adopts({fresh:pointer.version===treeVersion,capturedAtMs,startedAtMs:command.arrival})){command.outcome={kind:"served",waited,demanding:command.demanding,adoptedCaptureAfterArrival:pointer.capturedAt>=command.arrival||pointer.version===treeVersion};continue;}
   if(leader===undefined){leader={endsAt:now+1000+Math.floor(random()*199_000),capturedAt:now,version:treeVersion,owner:index};command.outcome={kind:"led",waited,demanding:command.demanding,adoptedCaptureAfterArrival:true};continue;}
   if(rules.verdict({waitedMilliseconds:waited,demanding:command.demanding,leaderLives:true},sealedPolicyV1)==="fallback")command.outcome={kind:command.demanding?"refused":"fallback",waited,demanding:command.demanding,adoptedCaptureAfterArrival:false};
  }
 }
 return commands.map(command=>command.outcome??{kind:"refused" as const,waited:Infinity,demanding:command.demanding,adoptedCaptureAfterArrival:false});
}

function violations(outcomes:readonly Outcome[]):readonly string[]{
 const found:string[]=[];
 for(const outcome of outcomes){
  const bound=outcome.demanding?lock.currentMaximumMilliseconds:lock.followerMaximumMilliseconds,text=JSON.stringify(outcome);
  if(!(outcome.waited<=bound+poll))found.push("waited beyond the bound "+text);
  if(outcome.kind==="served"&&!outcome.adoptedCaptureAfterArrival)found.push("served neither fresh nor by a capture that began after the waiter "+text);
  if(outcome.kind==="fallback"&&!(outcome.waited>lock.followerMaximumMilliseconds))found.push("fell back before the bound "+text);
  if(outcome.kind==="refused"&&!outcome.demanding)found.push("refused a command that is not demanding "+text);
 }
 return found;
}

test("under continuous edits no command waits behind a promotion beyond its bound, and the old fresh-only rule does starve (negative control)",()=>{
 const found=Array.from({length:40},(_,index)=>violations(simulate(index+1,true,shipped)).map(row=>"seed "+(index+1)+" "+row)).flat();
 expect(found).toEqual([]);
 const starved=Array.from({length:40},(_,index)=>simulate(index+1,true,freshOnly)).flat().filter(outcome=>!outcome.demanding&&outcome.waited>lock.followerMaximumMilliseconds);
 expect(starved.length,"the old rule keeps non-demanding commands waiting minutes under continuous edits").toBeGreaterThan(0);
},120_000);

test("property: over random edit timings every command ends within its bound, a non-demanding command is never refused, and every kind of ending occurs",()=>{
 const found:string[]=[],counts={served:0,fallback:0,led:0,refused:0};
 for(let seed=1000;seed<1300;seed++){const outcomes=simulate(seed,false,shipped);found.push(...violations(outcomes).map(row=>"seed "+seed+" "+row));for(const outcome of outcomes)counts[outcome.kind]++;}
 expect(found).toEqual([]);
 expect(counts.served).toBeGreaterThan(0);expect(counts.led).toBeGreaterThan(0);expect(counts.fallback).toBeGreaterThan(0);
},120_000);

const holdLock=(path:string)=>Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(path)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},60000);`],{stdout:"pipe"});
const german={SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined};

test("a command behind a promotion that never ends runs the newest sound snapshot after its short bound while the tree churns, and says so in both languages with age and digest",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),base=Date.now()+60_000,options={policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1},first=await resolveSealedImplementationV1(root,entry,options);setFixtureTreeV1(root,"B");
 mkdirSync(entry.directory,{recursive:true});writeFileSync(join(entry.directory,"holder.json"),JSON.stringify({pid:process.pid,startedAtMs:base}));
 const holder=holdLock(entry.lock);
 try{
  await holder.stdout.getReader().read();
  for(const demanding of[false,true]){
   let ticks=0,labels=["B","C"];const lines:string[]=[],policy={...testPolicyV1,lock:{...testPolicyV1.lock,followerMaximumMilliseconds:10_000,currentMaximumMilliseconds:30_000,pollMilliseconds:250}};
   const outcome=await resolveSealedImplementationV1(root,entry,{...options,policy,environment:german,...(demanding?{current:true}:{}),now:()=>base+ticks*250,sleep:async()=>{ticks++;setFixtureTreeV1(root,labels[ticks%2]!);},write:text=>{lines.push(text);}});
   const text=lines.join("");
   if(demanding){expect(outcome.status).toBe("busy");expect(ticks*250).toBeGreaterThan(29_000);expect(ticks*250).toBeLessThan(31_000);expect(text).not.toContain("drifted-served");}
   else{
    expect(outcome.status).toBe("drifted-served");expect(outcome.pointer.digest).toBe(first.pointer.digest);
    expect(ticks*250).toBeGreaterThan(9_000);expect(ticks*250).toBeLessThan(11_000);
    expect(text).toContain("drifted-served");expect(text).toContain(first.pointer.digest.slice(0,12));expect(text).toContain("Die laufende Beförderung");expect(text).toContain("The promotion in flight");expect(text).toMatch(/\d+ s/u);
   }
  }
 }finally{holder.kill();}
});

test("a waiter that began before the leader's capture adopts it although the tree drifted again: served, no second promotion",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1);let captures=0;
 const options={policy:testPolicyV1,capture:fixtureCaptureV1(root,fixtureEntryV1,()=>{captures++;}),loader:fixtureLoaderV1};
 await resolveSealedImplementationV1(root,entry,options);captures=0;setFixtureTreeV1(root,"B");
 let last=Date.now();const clock=()=>{last=Math.max(last+1,Date.now());return last;};
 let holding=false,releaseLeader:()=>void=()=>{};const leaderHolds=new Promise<void>(accept=>{releaseLeader=accept;});
 let leaderHasLock:()=>void=()=>{};const leaderLocked=new Promise<void>(accept=>{leaderHasLock=accept;});
 const leader=resolveSealedImplementationV1(root,entry,{...options,now:clock,step:async name=>{if(name==="reread"&&!holding){holding=true;leaderHasLock();await leaderHolds;}}});
 await leaderLocked;
 let attempts=0;
 const follower=resolveSealedImplementationV1(root,entry,{...options,now:clock,sleep:async()=>{attempts++;if(attempts===1){releaseLeader();await leader;setFixtureTreeV1(root,"C");}await new Promise(done=>setTimeout(done,5));}});
 const followed=await follower,led=await leader;
 expect(led.status).toBe("promoted");
 expect(followed.status).toBe("served");expect(followed.pointer.digest).toBe(led.pointer.digest);expect(captures,"one capture served both commands").toBe(1);
 expect(readSealedReceiptV1(entry,followed.pointer.digest)?.capturedAtMs).toBeGreaterThan(0);
});

test("a command that is not demanding and stages nothing never refuses: `busy` stays for demanding commands only",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:{...testPolicyV1,lock:{...testPolicyV1.lock,followerMaximumMilliseconds:300,currentMaximumMilliseconds:400}},capture:fixtureCaptureV1(root),loader:fixtureLoaderV1};
 await resolveSealedImplementationV1(root,entry,options);setFixtureTreeV1(root,"B");
 const holder=holdLock(entry.lock);
 try{
  await holder.stdout.getReader().read();
  expect((await resolveSealedImplementationV1(root,entry,options)).status).toBe("drifted-served");
  expect((await resolveSealedImplementationV1(root,entry,{...options,current:true})).status).toBe("busy");
  expect((await resolveSealedImplementationV1(root,entry,{...options,stage:true})).status).toBe("busy");
  const outcome=await withPromotionLockV1(entry,{policy:options.policy,signal:new AbortController().signal,sleep:async()=>{},now:(()=>{let t=0;return()=>(t+=100);})(),step:()=>{},served:()=>false,waiting:()=>{},demanding:true},async()=>"never");
  expect(outcome).toBeUndefined();
 }finally{holder.kill();}
});

test("a start chases the coherence of the door and its kernels only inside its own wait bound, so continuous edits cannot make it promote every kernel again and again",()=>{
 const base={attempt:0,accepted:true,driftedServed:false,coherent:false,elapsedMilliseconds:0,current:false};
 expect(partitionRetryAllowedV1(base)).toBe(true);
 expect(partitionRetryAllowedV1({...base,elapsedMilliseconds:lock.followerMaximumMilliseconds}),"an ordinary command is out of time at its bound").toBe(false);
 expect(partitionRetryAllowedV1({...base,elapsedMilliseconds:lock.followerMaximumMilliseconds,current:true}),"a command that needs the current tree has its longer bound").toBe(true);
 expect(partitionRetryAllowedV1({...base,elapsedMilliseconds:lock.currentMaximumMilliseconds,current:true})).toBe(false);
 expect(partitionRetryAllowedV1({...base,elapsedMilliseconds:lock.currentMaximumMilliseconds*3/4,current:true,lastAttemptMilliseconds:lock.currentMaximumMilliseconds*3/4}),"a round that is expected to end after the bound is not started").toBe(false);
 expect(partitionRetryAllowedV1({...base,elapsedMilliseconds:1_000,current:true,lastAttemptMilliseconds:1_000})).toBe(true);
 expect(partitionRetryAllowedV1({...base,driftedServed:true}),"the promotion in flight is still flying").toBe(false);
 expect(partitionRetryAllowedV1({...base,accepted:false})).toBe(false);
 expect(partitionRetryAllowedV1({...base,coherent:true})).toBe(false);
 expect(partitionRetryAllowedV1({...base,attempt:4})).toBe(false);
 expect(partitionRetryAllowedV1({...base,attempt:3})).toBe(true);
});
