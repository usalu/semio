/** 🔄️ Contract: the explicit `stale-daemon` class of `repo fleet collect` ends the replica daemon only when it waits for newer code of its worktree, answers the same table as an independent Python oracle, never signals a process it cannot identify by its beat, and is known to the worker's real collectors and the closed class set.
 * @see ../../🔄️stale-daemon/🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1,fleetCollectTextV1}from"../../🟦️.ts";
import{collectStaleDaemonV1,decideStaleDaemonV1,type StaleDaemonFactsV1,type StaleDaemonPortsV1}from"../../🔄️stale-daemon/🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import vectors from"../🧫️fixtures/stale-daemon.json"with{type:"json"};

const SCHEMA=join(import.meta.dir,"..","..","🧬️schema","🔣️.json"),ORACLE=join(import.meta.dir,"..","🐍️.py");
const oracle=(work:Record<string,unknown>):{daemons:{action:string;reason:string}[]}=>{
 const run=spawnSync("python3",["-I",ORACLE,SCHEMA],{input:JSON.stringify(work),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const WAITING={ok:false,reason:"waiting: Store call refused: an earlier store call did not return within its deadline"};
const world=(pending:{ok:boolean;reason:string}|undefined,options:Readonly<{terminate?:boolean;identified?:boolean}>={}):StaleDaemonPortsV1&{ended:number[];spared:unknown[]}=>{
 const ended:number[]=[],spared:unknown[]=[],start=1_000_000_000-600_000;
 return{ended,spared,spare:()=>[{pid:4300,startMs:start+5}],now:()=>1_000_000_000,beat:()=>({pid:4242,startMs:start}),alive:()=>true,startOf:()=>options.identified===false?undefined:start,self:()=>false,attest:()=>pending===undefined?{known:true}:{known:true,pending},terminate:async target=>{ended.push(target.pid);spared.push(target.spare);return options.terminate!==false;}};
};
const run=(ports:StaleDaemonPortsV1,dryRun:boolean)=>collectStaleDaemonV1(ports,{dryRun});

test("the class is explicit, requestable, in the closed set and known to the real collectors",()=>{
 expect(FLEET_COLLECT_CLASSES_V1).toContain("stale-daemon");
 expect((P.explicitClasses as readonly string[]).includes("stale-daemon")).toBe(true);
 expect((P.classes as readonly string[]).includes("stale-daemon")).toBe(false);
 expect(Object.keys(realFleetCollectorsV1({root:"/w",environment:{}}))).toContain("stale-daemon");
 expect(createFleetCollectRequestV1({requester:"g1-server",target:"g1-m16",classes:["stale-daemon"],dryRun:false,nowMs:1}).classes).toEqual(["stale-daemon"]);
});

test("the decision table equals its fixture and an independent Python oracle on 3000 random facts",()=>{
 for(const row of vectors.decisions)expect(decideStaleDaemonV1(row.facts as unknown as StaleDaemonFactsV1),row.name).toEqual(row.expect as never);
 expect(oracle({daemons:vectors.decisions.map(row=>row.facts)}).daemons).toEqual(vectors.decisions.map(row=>row.expect));
 let seed=20261210;const next=(count:number):number=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/65536)%count;};
 const edges=[0,1,299999,300000,300001,3600000],reasons=["waiting: x","waiting","self-check exited with 1","","undefined is not an object"];
 const facts:StaleDaemonFactsV1[]=Array.from({length:3000},()=>{
  const now=1_000_000_000,start=now-(next(2)===0?edges[next(edges.length)]!:next(7200000)),pending=next(4)===0?undefined:{ok:next(3)===0,reason:reasons[next(reasons.length)]!};
  return{beat:next(8)===0?undefined:{pid:1+next(9000),startMs:start},alive:next(8)!==0,startOf:next(6)===0?undefined:start+[0,1999,2000,2001,9000,-2001][next(6)]!,self:next(9)===0,nowMs:now,attest:next(7)===0?{known:false}:pending===undefined?{known:true}:{known:true,pending}};
 });
 const answered=oracle({daemons:facts}).daemons;
 facts.forEach((fact,at)=>expect(decideStaleDaemonV1(fact),JSON.stringify(fact)).toEqual(answered[at] as never));
 expect(new Set(answered.map(row=>row.reason)).size).toBe(9);
});

test("a daemon that waits for newer code is ended once, pinned by pid and creation time; a dry run ends nothing",async()=>{
 const dry=world(WAITING),done=world(WAITING);
 const preview=await run(dry,true),ended=await run(done,false);
 expect(dry.ended).toEqual([]);
 expect(preview.items).toEqual([{path:"replica daemon 4242",bytes:0,reason:"daemon-candidate-waiting"}]);
 expect(done.ended).toEqual([4242]);
 expect(done.spared).toEqual([[{pid:4300,startMs:1_000_000_000-600_000+5}]]);
 expect(ended.items?.length).toBe(1);
 expect(ended.bytes).toBe(0);
});

test("a daemon without a newer waiting candidate, or one that cannot be identified, is kept and never signalled",async()=>{
 for(const[ports,reason]of[[world(undefined),"daemon-no-candidate"],[world({ok:false,reason:"self-check exited with 1: boom"}),"daemon-candidate-fails"],[world(WAITING,{identified:false}),"daemon-identity-unknown"]]as const){
  const out=await run(ports,false);
  expect(ports.ended).toEqual([]);
  expect(out.items).toEqual([]);
  expect(out.kept).toEqual([{reason,count:1,bytes:0}]);
 }
});

test("a daemon that survives its termination is kept as terminate-failed",async()=>{
 const ports=world(WAITING,{terminate:false}),out=await run(ports,false);
 expect(ports.ended).toEqual([4242]);
 expect(out.kept).toEqual([{reason:"terminate-failed",count:1,bytes:0}]);
 expect(out.items).toEqual([]);
});

test("every reason the table can answer has a text in both languages",()=>{
 const reasons=new Set(vectors.decisions.map(row=>row.expect.reason).concat(["terminate-failed"]));
 for(const reason of reasons)for(const language of["en","de"]as const)expect(fleetCollectTextV1(language,`reason.${reason}`).length,`${language} ${reason}`).toBeGreaterThan(10);
});
