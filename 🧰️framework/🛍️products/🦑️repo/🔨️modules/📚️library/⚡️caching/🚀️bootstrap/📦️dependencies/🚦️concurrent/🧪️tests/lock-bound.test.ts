/** ⏲️ The lock bound is judged by wall time and by moved progress lines, equal to an independent Python model, and a breach aborts the run, reports bilingually and fails after the declared grace. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import fixture from "./lock-bound.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {boundConcurrentLockV1,concurrentLockBreachV1,type ConcurrentLockBoundPortsV1} from "../🟦️.ts";

const oracle=`import json,sys
d=json.loads(sys.argv[1]);b=d["bound"];out={}
for c in d["cases"]:
    if c["nowMs"]-c["startedMs"]>=b["maximumMilliseconds"]: r="wall-time"
    elif c["nowMs"]-max(c["progressMs"],c["startedMs"])>=b["noProgressMilliseconds"]: r="no-progress"
    else: r=None
    out[c["id"]]=r
print(json.dumps(out))`;

test("the breach equals an independent Python model on every case and the fixture bound is the schema bound",()=>{
 expect(fixture.bound).toEqual({maximumMilliseconds:schema.$defs.Protocol.const.lock.maximumMilliseconds,noProgressMilliseconds:schema.$defs.Protocol.const.lock.noProgressMilliseconds});
 const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify(fixture)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const independent=JSON.parse(run.stdout);
 for(const row of fixture.cases)expect(concurrentLockBreachV1(row,fixture.bound),row.id).toBe(row.breach);
 for(const row of fixture.cases)expect(independent[row.id],row.id).toBe(row.breach);
});

const harness=()=>{
 let now=0;const taps=new Set<(at:number)=>void>(),timers:Array<()=>void>=[],aborted:Error[]=[],reports:string[]=[];
 const ports:ConcurrentLockBoundPortsV1={now:()=>now,tap:listener=>{taps.add(listener);return()=>{taps.delete(listener);};},every:(_,tick)=>{timers.push(tick);return()=>{timers.splice(timers.indexOf(tick),1);};},sleep:()=>Promise.resolve()};
 return{ports,aborted,reports,advance:(to:number)=>{now=to;for(const tick of [...timers])tick();},progress:()=>{for(const tap of taps)tap(now);},timers:()=>timers.length,taps:()=>taps.size};
};

test("a run that ends in time is returned and leaves no timer or tap behind",async()=>{
 const h=harness();
 expect(await boundConcurrentLockV1(async()=>"done",reason=>h.aborted.push(reason),h.ports)).toBe("done");
 expect(h.timers()).toBe(0);expect(h.taps()).toBe(0);expect(h.aborted).toEqual([]);
});

test("a silent run is aborted with the English and German refusal after the no-progress bound, and progress postpones it",async()=>{
 const h=harness();
 const pending=boundConcurrentLockV1(()=>new Promise<string>(()=>{}),reason=>h.aborted.push(reason),h.ports,row=>h.reports.push(row.breach));
 h.advance(500000);h.progress();h.advance(1000000);expect(h.aborted).toEqual([]);
 h.advance(1100000);
 await expect(pending).rejects.toThrow("dependencies lock reported no progress for 600 s");
 expect(h.aborted.length).toBe(1);expect(h.aborted[0]!.message).toContain("meldete 600 s lang keinen Fortschritt");
 expect(h.reports).toEqual(["no-progress"]);expect(h.timers()).toBe(0);expect(h.taps()).toBe(0);
});

test("a run that keeps reporting progress is still aborted at the wall-time bound",async()=>{
 const h=harness();
 const pending=boundConcurrentLockV1(()=>new Promise<string>(()=>{}),reason=>h.aborted.push(reason),h.ports,row=>h.reports.push(row.breach));
 for(let at=300000;at<1800000;at+=300000){h.advance(at);h.progress();}
 expect(h.aborted).toEqual([]);h.advance(1800000);
 await expect(pending).rejects.toThrow("ran for 1800 s, past its bound of 1800 s");
 expect(h.reports).toEqual(["wall-time"]);
});
