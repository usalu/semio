import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import vectors from "./🔣️.json" with {type:"json"};
import reasons from "./clone-reasons.json" with {type:"json"};
import {snapshotCloneHeartbeatV1} from "../🟦️.ts";
import {snapshotTextV1} from "../../📖️texts/🟦️.ts";
import type {SnapshotCloneReasonV1} from "../../🟦️.ts";

for(const outcome of vectors.outcomes)test(`clone heartbeat stops on ${outcome}`,async()=>{
 let now=0,tick=()=>{},cleared=false;const control=new AbortController();
 const seconds:number[]=[];
 const promise=snapshotCloneHeartbeatV1(async()=>{
  for(const time of vectors.ticks){now=time;tick();}
  if(outcome==="cancel"){control.abort(Error("cancel"));control.signal.throwIfAborted();}
  if(outcome==="failure")throw Error(outcome);
 },value=>seconds.push(value),{now:()=>now,start:(callback,interval)=>{expect(interval).toBe(vectors.interval);tick=()=>{if(!cleared)callback();};return ()=>{cleared=true;};}});
 if(outcome==="success")await promise;else await expect(promise).rejects.toThrow(outcome);
 expect(cleared).toBe(true);now+=vectors.interval;tick();expect(seconds).toEqual(vectors.seconds);
});

test("SQLite independently converts the timing vectors",()=>{
 const result=Bun.spawnSync(["repo","tools","exec","--light","python","--",fileURLToPath(new URL("./🔮️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(result.exitCode).toBe(0);expect(JSON.parse(result.stdout.toString())).toEqual(vectors.seconds);
});

test("clone heartbeat describes planned entries in both languages",()=>{
 expect(snapshotTextV1("en","capture.clone.wait",{lane:"repo-3",files:178942,seconds:30})).toBe("Still cloning into lane repo-3 after 30 s; 178942 source snapshot entries planned.");
 expect(snapshotTextV1("de","capture.clone.wait",{lane:"repo-3",files:178942,seconds:30})).toBe("Klone nach 30 s weiterhin in Lane repo-3; 178942 Einträge der Quelltext-Momentaufnahme geplant.");
});

test("clone reasons match the language-neutral vectors and SQLite reference",()=>{
 const query="import json,sqlite3,sys; rows=json.load(open(sys.argv[1],encoding='utf-8')); db=sqlite3.connect(':memory:'); db.execute('create table reasons(reason text,en text,de text)'); db.executemany('insert into reasons values(:reason,:en,:de)',rows); print(json.dumps(db.execute('select en,de from reasons order by reason').fetchall()))";
 const result=Bun.spawnSync(["repo","tools","exec","--light","python","--","-c",query,fileURLToPath(new URL("./clone-reasons.json",import.meta.url))]);
 expect(result.exitCode).toBe(0);
 const actual=[...reasons].sort((a,b)=>a.reason.localeCompare(b.reason,"en")).map(row=>{
  const reason=row.reason as SnapshotCloneReasonV1,key=`capture.clone.reason.${reason}` as const,values:Record<string,string>=reason==="donor"?{donor:"main"}:{};
  return [snapshotTextV1("en",key,values),snapshotTextV1("de",key,values)];
 });
 expect(actual).toEqual(JSON.parse(result.stdout.toString()));
});
