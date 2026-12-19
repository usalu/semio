/** 🧟️ A waiter ends its wait on a holder that is provably stuck: the verdict equals an independent Python model, a stuck holder is reclaimed through the guarded path and the wait fails fast with a bilingual refusal when it cannot be, while a holder that keeps renewing is waited for up to the long limit. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import type {ResourceLease} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import fixture from "./holder-stuck.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {concurrentHolderVerdictV1,concurrentTextV1,type ConcurrentEventV1,type ConcurrentHolderV1} from "../🟦️.ts";
import {acquireConcurrentLeaseV1,type ConcurrentLeasePortsV1} from "../💾️storage/🟦️.ts";

const protocol=schema.$defs.Protocol.const;
const oracle=`import json,sys
d=json.loads(sys.argv[1]);b=d["bound"];out={}
for c in d["cases"]:
    s=c["silentMs"];p=c.get("progressSilentMs")
    if s>=b["holderSilentMilliseconds"]: r="silent"
    elif p is not None and p>=b["holderNoProgressMilliseconds"] and s>=b["silentMilliseconds"]: r="no-progress"
    else: r=None
    out[c["id"]]=r
print(json.dumps(out))`;

test("the verdict equals an independent Python model on every case and the fixture bound is the schema bound",()=>{
 expect(fixture.bound).toEqual({silentMilliseconds:protocol.wait.silentMilliseconds,holderSilentMilliseconds:protocol.wait.holderSilentMilliseconds,holderNoProgressMilliseconds:protocol.wait.holderNoProgressMilliseconds});
 const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify(fixture)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const independent=JSON.parse(run.stdout);
 for(const row of fixture.cases){expect(concurrentHolderVerdictV1(row,fixture.bound),row.id).toBe(row.verdict);expect(independent[row.id],row.id).toBe(row.verdict);}
});

const holder=(silentMs:number,progressSilentMs?:number):ConcurrentHolderV1&{ancestor:boolean}=>({pid:86343,command:"loader.js",sinceMs:1,silentMs,...progressSilentMs===undefined?{}:{progressSilentMs},mode:"exclusive",ancestor:false});
const make=(view:(clock:number)=>ConcurrentHolderV1&{ancestor:boolean},reclaimedFreesAfter:number|null=null)=>{
 let clock=0,freed=false;const events:ConcurrentEventV1[]=[],reclaims:{at:number;stuck:boolean}[]=[];
 const ports:ConcurrentLeasePortsV1={acquire:async()=>freed?{resource:"x",mode:"exclusive",release(){}} as ResourceLease:null,observe:()=>({live:[view(clock)],gone:[]}),reclaim:(_resource,_holder,stuck)=>{reclaims.push({at:clock,stuck});if(stuck&&reclaimedFreesAfter!==null&&reclaims.filter(row=>row.stuck).length>=reclaimedFreesAfter)freed=true;},sleep:async ms=>{clock+=ms;},now:()=>clock,report:event=>{events.push(event);},signal:new AbortController().signal};
 return{ports,events,reclaims,get clock(){return clock;}};
};
const day=21_600_000;

test("a silent holder is named once as stuck, reclaimed on every round and, once reclaimed, the wait ends at once",async()=>{
 const run=make(clock=>holder(protocol.wait.holderSilentMilliseconds+clock),3);
 expect(await acquireConcurrentLeaseV1("build","/w","exclusive",run.ports,day)).not.toBeNull();
 expect(run.events.filter(event=>event.event==="holder-stuck")).toEqual([expect.objectContaining({resource:"build",reason:"silent",holder:expect.objectContaining({pid:86343})})]);
 expect(run.reclaims.every(row=>row.stuck)).toBe(true);expect(run.clock).toBeLessThan(protocol.wait.holderStuckWaitMilliseconds);
});

test("a holder that cannot be reclaimed ends the wait after the declared stuck wait, in both languages, instead of after the long limit",async()=>{
 const run=make(clock=>holder(14_000_000+clock,14_000_000+clock));
 const failure=await acquireConcurrentLeaseV1("build","/w","exclusive",run.ports,day).then(()=>null,error=>error as Error);
 expect(failure?.message).toContain("could not be reclaimed within "+protocol.wait.holderStuckWaitMilliseconds/1000+" s");expect(failure?.message).toContain("ließ sich innerhalb von "+protocol.wait.holderStuckWaitMilliseconds/1000+" s nicht zurückfordern");
 expect(run.clock).toBeGreaterThanOrEqual(protocol.wait.holderStuckWaitMilliseconds);expect(run.clock).toBeLessThan(protocol.wait.holderStuckWaitMilliseconds+2*protocol.wait.progressMilliseconds);
 expect(run.events.filter(event=>event.event==="holder-stuck").length).toBe(1);
});

test("a holder that keeps renewing and progressing is waited for up to the long limit and is only ever reclaimed without the proof",async()=>{
 const run=make(()=>holder(2000,1000));
 await expect(acquireConcurrentLeaseV1("build","/w","exclusive",run.ports,3_600_000)).rejects.toThrow("declared maximum");
 expect(run.events.some(event=>event.event==="holder-stuck")).toBe(false);expect(run.reclaims.length).toBeGreaterThan(0);expect(run.reclaims.every(row=>!row.stuck)).toBe(true);
});

test("the stuck texts are declared in both languages with the same placeholders",()=>{
 for(const name of ["holder-stuck","holderStuck"]){
  const placeholders=(language:"en"|"de")=>[...new Set((schema.$defs.Texts.const[language][name as "holderStuck"].match(/\{[a-z]+\}/gu)??[]))].sort();
  expect(placeholders("de"),name).toEqual(placeholders("en"));
  for(const language of ["en","de"])expect(concurrentTextV1(language,name,{pid:1,command:"c",resource:"build",silent:1,progress:2,limit:3,seconds:4})).not.toMatch(/\{[a-z]+\}/u);
 }
});
