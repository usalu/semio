/** 🧪️ DRAFT: TS planners against the vectors and the independent Python oracle.
 * @see ./oracle.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {arbiterPlanV1,imageMinimumV1,rcguOrphansV1,sealDecisionV1} from "./🟦️.ts";

const here=import.meta.dir,vectors=JSON.parse(readFileSync(here+"/vectors.json","utf8"));
const oracle=JSON.parse(spawnSync("python3",["-I",here+"/oracle.py",here+"/vectors.json"],{encoding:"utf8"}).stdout);

test("rcgu planner equals vectors and oracle",()=>{
 vectors.rcgu.forEach((c:any,i:number)=>{const got=rcguOrphansV1(c.files,c.running);expect(got,c.name).toEqual(c.remove);expect(got,c.name).toEqual(oracle.rcgu[i]);});
});
test("seal decision equals the table, the oracle and covers all 24 combinations",()=>{
 vectors.seal.forEach((c:any,i:number)=>{const got=sealDecisionV1(c);expect([got.action,got.reason]).toEqual([c.action,c.reason]);expect([got.action,got.reason]).toEqual(oracle.seal[i]);});
 const py=JSON.parse(spawnSync("python3",["-I","-c",`import json,itertools;print(json.dumps([list(t) for t in itertools.product([True,False],[True,False],["ok","failed","n/a"],[True,False])]))`],{encoding:"utf8"}).stdout);
 expect(py.length).toBe(24);
 for(const [finished,sharedHas,seal,emergency] of py){const got=sealDecisionV1({finished,sharedHas,seal,emergency});if(!finished)expect(got.reason).toBe("unfinished");else if(sharedHas)expect(got.reason).toBe("already-shared");else if(seal==="ok")expect(got.reason).toBe("sealed-first");else expect(got.action).toBe(emergency?"evict":"keep");}
});
test("arbiter plan equals expectation and oracle",()=>{
 vectors.arbiter.forEach((c:any,i:number)=>{const got=arbiterPlanV1(c);expect(got,c.name).toEqual(c.expect);expect(got,c.name).toEqual(oracle.arbiter[i]);});
});
test("image minimum equals expectation and oracle",()=>{
 vectors.image.forEach((c:any,i:number)=>{const got=imageMinimumV1(c);expect(got,c.name).toEqual(c.expect);expect(got,c.name).toEqual(oracle.image[i]);});
});
