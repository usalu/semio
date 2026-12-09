import {expect,test} from "bun:test";
import {drainCutDueV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import vector from "./🔣️.json";

/** 🚰️ Contract: a draining host service cuts its plans in flight at once when no connection awaits an answer (a leftover read of a gone client must not hold its memory for the stall bound), and otherwise keeps the drain bounds: a reload by the stall bound without progress, anything else by the grace.
 * @see ../../🏛️service/🌐️host/🟨️.mjs `drainCutDueV1`, `drainAndExit` */
test("every vector decides the cut of a drain as stored",()=>{
 for(const item of vector.cases)expect(drainCutDueV1(item),item.name).toBe(item.cut);
});

test("an independent formulation agrees on a grid of drain states",()=>{
 const independent=(reload:boolean,now:number,began:number,progress:number,consumers:number,stall:number)=>{
  if(consumers===0)return true;
  const quiet=reload?now-Math.max(began,progress):now-began;
  return quiet>=(reload?stall:5000);
 };
 for(const reload of [true,false])for(const consumers of [0,1,3])for(const now of [10_000,100_000,2_000_000,5_000_000])for(const progress of [0,50_000,1_900_000])
  expect(drainCutDueV1({reload,nowMs:now,beganMs:5_000,lastProgressMs:progress,consumers,stallMilliseconds:1_800_000}),JSON.stringify({reload,consumers,now,progress})).toBe(independent(reload,now,5_000,progress,consumers,1_800_000));
});
