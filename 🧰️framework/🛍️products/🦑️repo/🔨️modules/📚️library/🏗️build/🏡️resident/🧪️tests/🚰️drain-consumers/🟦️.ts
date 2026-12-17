import {expect,test} from "bun:test";
import {drainCutDueV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import vector from "./🔣️.json";

/** 🚰️ Contract: a draining host service cuts its plans in flight at once when no connection awaits an answer (a leftover read of a gone client must not hold its memory), a superseded or reloading service waits for its consumers however long it takes (a promotion drains, it never kills), and only an explicit end (`stop`, `memory`, `access-denied`) cuts after the grace.
 * @see ../../🏛️service/🌐️host/🟨️.mjs `drainCutDueV1`, `drainAndExit` */
test("every vector decides the cut of a drain as stored",()=>{
 for(const item of vector.cases)expect(drainCutDueV1({reason:item.reason,nowMs:item.nowMs,beganMs:item.beganMs,consumers:item.consumers}),item.name).toBe(item.cut);
});

test("an independent formulation agrees on a grid of drain states",()=>{
 const independent=(reason:string,now:number,began:number,consumers:number)=>consumers===0||(!(reason==="reload"||reason==="superseded")&&now-began>=5000);
 for(const reason of["reload","superseded","stop","memory","access-denied","SIGTERM"])for(const consumers of [0,1,3])for(const now of [10_000,100_000,2_000_000,90_000_000])
  expect(drainCutDueV1({reason,nowMs:now,beganMs:5_000,consumers}),JSON.stringify({reason,consumers,now})).toBe(independent(reason,now,5_000,consumers));
});
