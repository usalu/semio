/** 🧾️ Contract of the reservation reconciliation: exactly one effective reservation per live owned process tree, identity by pid + start + boot, explicit over synthetic, phase end releases; equal to the Python model on named and generated grants.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {requirePinnedTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {endPhaseV1,reconcileReservationsV1,treeKeyV1,type TreeGrantV1,type TreeIdentityV1} from "../🟦️.ts";

const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const python=(input:unknown):any=>{const result=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify(input),encoding:"utf8",maxBuffer:1<<26});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);};
const tree=(pid:number,startMs=1000,bootId="b1"):TreeIdentityV1=>({pid,startMs,bootId});
const grant=(id:string,owner:TreeIdentityV1,kind:"explicit"|"synthetic",megabytes:number,sinceMs=0,phase="compile",ended=false):TreeGrantV1=>({id,owner,kind,phase,megabytes,sinceMs,ended});
const live=(...owners:TreeIdentityV1[])=>new Set(owners.map(treeKeyV1));

test("one tree holding a synthetic and an explicit grant has ONE reservation: the explicit one",()=>{
 const owner=tree(10),result=reconcileReservationsV1([grant("s",owner,"synthetic",3600,5),grant("e",owner,"explicit",900,1)],"b1",live(owner));
 expect(result.reservations).toEqual([{key:"10:1000:b1",megabytes:900,grantId:"e",kind:"explicit",phase:"compile"}]);
 expect(result.totalMegabytes).toBe(900);
 expect(result.released).toEqual([{id:"s",reason:"superseded"}]);
});

test("the phase end releases the grant and the tree keeps the next phase's reservation",()=>{
 const owner=tree(10),grants=[grant("c",owner,"explicit",900,1,"compile"),grant("l",owner,"explicit",4000,2,"link")],ended=endPhaseV1(grants,owner,"compile");
 const result=reconcileReservationsV1(ended,"b1",live(owner));
 expect(result.totalMegabytes).toBe(4000);
 expect(result.released).toEqual([{id:"c",reason:"phase-ended"}]);
 expect(reconcileReservationsV1(endPhaseV1(ended,owner,"link"),"b1",live(owner)).totalMegabytes).toBe(0);
});

test("a reused pid with another start, a dead owner and another boot are not the live tree",()=>{
 const old=tree(10,1000),reused=tree(10,2000),dead=tree(11),other=tree(12,1000,"b0");
 const result=reconcileReservationsV1([grant("old",old,"explicit",500),grant("new",reused,"synthetic",700),grant("dead",dead,"explicit",800),grant("boot",other,"explicit",900)],"b1",live(reused,other));
 expect(result.reservations.map(row=>row.grantId)).toEqual(["new"]);
 expect(result.released).toEqual([{id:"boot",reason:"stale-boot"},{id:"dead",reason:"owner-dead"},{id:"old",reason:"owner-dead"}]);
});

test("equal explicit grants: the newest phase wins, then the larger, then the smaller id",()=>{
 const owner=tree(10);
 expect(reconcileReservationsV1([grant("a",owner,"explicit",100,1),grant("b",owner,"explicit",50,2)],"b1",live(owner)).reservations[0]!.grantId).toBe("b");
 expect(reconcileReservationsV1([grant("a",owner,"explicit",100,2),grant("b",owner,"explicit",200,2)],"b1",live(owner)).reservations[0]!.grantId).toBe("b");
 expect(reconcileReservationsV1([grant("b",owner,"explicit",100,2),grant("a",owner,"explicit",100,2)],"b1",live(owner)).reservations[0]!.grantId).toBe("a");
});

test("the reconciliation equals the Python model and always leaves at most one reservation per tree, each grant either counted or released once",()=>{
 let seed=459;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
 const cases=Array.from({length:400},()=>{
  const grants=Array.from({length:next(9)},(_,index)=>grant(`g${index}`,tree(1+next(4),1000+next(2),next(5)===0?"b0":"b1"),next(2)?"explicit":"synthetic",next(5000),next(6),["compile","link"][next(2)]!,next(4)===0));
  const aliveKeys=[...new Set(grants.map(row=>treeKeyV1(row.owner)))].filter(()=>next(5)!==0);
  return {grants,bootId:"b1",alive:aliveKeys};
 });
 const answer=python({cases});
 cases.forEach((row,index)=>{
  const result=reconcileReservationsV1(row.grants,row.bootId,new Set(row.alive));
  expect(result).toEqual(answer[index]);
  expect(new Set(result.reservations.map(item=>item.key)).size).toBe(result.reservations.length);
  expect(result.reservations.length+result.released.length).toBe(row.grants.length);
 });
});
