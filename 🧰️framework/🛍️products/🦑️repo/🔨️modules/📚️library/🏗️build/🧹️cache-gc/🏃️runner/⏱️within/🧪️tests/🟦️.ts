import {expect,test} from "bun:test";
import Ajv from "ajv";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema.json" with {type:"json"};
import {cacheWithinShareV1,orderCacheWithinStagesV1,runCacheWithinV1} from "../🟦️.ts";

const ids=(rows:readonly {id:string}[])=>rows.map(row=>row.id);
const gib=2**30;

test("the authored rates validate and name the two areas the earlier hard runs freed fastest",()=>{
 expect(new Ajv().validate(schema,policy)).toBe(true);
 expect(ids(orderCacheWithinStagesV1([{id:"remote-cache"},{id:"cargo-store"},{id:"graph"},{id:"unit-cache"}]))).toEqual(["unit-cache","cargo-store","remote-cache","graph"]);
});

test("the share is an equal part of the time that is left",()=>{
 expect(cacheWithinShareV1(180000,3)).toBe(60000);
 expect(cacheWithinShareV1(0,3)).toBe(0);
 expect(cacheWithinShareV1(10,0)).toBe(0);
});

test("a slow area that would eat the whole run is cut at its share and the fast areas still free the target",async()=>{
 let free=0,clock=0;const ran:string[]=[],seen:Record<string,number>={};
 const outcomes=await runCacheWithinV1({stages:[{id:"slow"},{id:"unit-cache"},{id:"cargo-store"}],withinMilliseconds:900,marginMilliseconds:0,targetBytes:20*gib,rates:{"unit-cache":520,"cargo-store":480},now:()=>clock+Date.now(),freed:()=>free,
  run:async(id,signal)=>{
   ran.push(id);const began=Date.now();
   if(id==="slow"){await new Promise<void>((accept,reject)=>{signal.addEventListener("abort",()=>reject(signal.reason),{once:true});});return;}
   await new Promise<void>(accept=>setTimeout(accept,20));free+=id==="unit-cache"?11*gib:10*gib;seen[id]=Date.now()-began;
  }});
 expect(ran).toEqual(["unit-cache","cargo-store"]);
 expect(outcomes.map(row=>[row.id,row.outcome])).toEqual([["unit-cache","done"],["cargo-store","done"],["slow","skipped"]]);
 expect(free).toBe(21*gib);
});

test("when the fast areas free less than the target the slow one is cut at its own share and the run ends inside the limit",async()=>{
 let free=0;const began=Date.now();
 const outcomes=await runCacheWithinV1({stages:[{id:"slow"},{id:"unit-cache"}],withinMilliseconds:600,marginMilliseconds:0,targetBytes:20*gib,rates:{"unit-cache":10},now:Date.now,freed:()=>free,
  run:async(id,signal)=>{
   if(id==="slow"){await new Promise<void>((accept,reject)=>{signal.addEventListener("abort",()=>reject(signal.reason),{once:true});});return;}
   await new Promise<void>(accept=>setTimeout(accept,10));free+=5*gib;
  }});
 expect(outcomes.map(row=>[row.id,row.outcome])).toEqual([["unit-cache","done"],["slow","cut"]]);
 expect(Date.now()-began).toBeLessThan(900);
 expect(outcomes[1]!.milliseconds).toBeLessThan(700);
 expect(free).toBe(5*gib);
});

test("a stage that fails for another reason fails the run and the caller's abort ends it",async()=>{
 await expect(runCacheWithinV1({stages:[{id:"a"}],withinMilliseconds:100,marginMilliseconds:0,targetBytes:1,now:Date.now,freed:()=>0,run:async()=>{throw Error("boom");}})).rejects.toThrow("boom");
 const outer=new AbortController();outer.abort();
 await expect(runCacheWithinV1({stages:[{id:"a"}],withinMilliseconds:100,marginMilliseconds:0,targetBytes:1,now:Date.now,freed:()=>0,signal:outer.signal,run:async()=>{}})).rejects.toBeDefined();
});
