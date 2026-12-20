import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFleetNonceWindowV1,FLEET_NONCE_WINDOW_POLICY_V1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

type StepV1={at:number;key:string};
type CaseV1={name:string;lifetimeMilliseconds:number;maximumNonces?:number;bucketMilliseconds?:number;steps?:StepV1[];generate?:{count:number;from:number;step:number};expected:string[]};

const stepsOf=(row:CaseV1):StepV1[]=>row.steps??Array.from({length:row.generate!.count},(_,index)=>({at:row.generate!.from+index*row.generate!.step,key:"k"+index}));
const play=(row:CaseV1):string[]=>{const window=createFleetNonceWindowV1({lifetimeMilliseconds:row.lifetimeMilliseconds,...row.maximumNonces===undefined?{}:{maximumNonces:row.maximumNonces},...row.bucketMilliseconds===undefined?{}:{bucketMilliseconds:row.bucketMilliseconds}});return stepsOf(row).map(step=>window.admit(step.key,step.at));};

/** 🪟️ Contract: the window of seen nonces answers fresh, replay and full as the independent model does, expires by whole buckets, and never scans the table: the work of a request does not grow with the number of live entries.
 * @see ../🟦️.ts */
test("the window answers every vector as the vectors say",()=>{
 for(const row of cases.cases as CaseV1[]){const got=play(row);if(row.generate!==undefined)expect({name:row.name,all:new Set(got).size===1&&got[0]==="fresh"}).toEqual({name:row.name,all:true});else expect({name:row.name,got}).toEqual({name:row.name,got:row.expected});}
});

test("the window equals the independent Python model on the vectors and on 300 seeded cases",()=>{
 let seed=20261219;const next=()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
 const rows:CaseV1[]=(cases.cases as CaseV1[]).filter(row=>row.steps!==undefined);
 for(let count=0;count<300;count++){
  let at=0;const steps:StepV1[]=[];
  for(let step=0;step<80;step++){at+=Math.floor(next()*700);steps.push({at,key:"k"+Math.floor(next()*40)});}
  rows.push({name:"seeded "+count,lifetimeMilliseconds:1000+Math.floor(next()*6000),maximumNonces:1+Math.floor(next()*30),bucketMilliseconds:[1,10,250,1000][Math.floor(next()*4)]!,steps,expected:[]});
 }
 const directory=mkdtempSync(join(tmpdir(),"nonce-window-")),scratch=join(directory,"seeded.json");
 writeFileSync(scratch,JSON.stringify({cases:rows.map(({name,lifetimeMilliseconds,maximumNonces,bucketMilliseconds,steps})=>({name,lifetimeMilliseconds,maximumNonces,bucketMilliseconds,steps}))}));
 const answer=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),scratch,join(import.meta.dir,"..","🧬️schema","🔣️.json")]);
 rmSync(directory,{recursive:true,force:true});
 expect(answer.stderr.toString()).toBe("");
 const model=JSON.parse(answer.stdout.toString()) as string[][];
 for(const [index,row] of rows.entries())expect({name:row.name,got:play(row)}).toEqual({name:row.name,got:model[index]});
});

test("the authored table holds a fleet burst: 1 200 000 live entries and the work of a request stays flat",()=>{
 expect(FLEET_NONCE_WINDOW_POLICY_V1.maximumNonces).toBe(1200000);
 const window=createFleetNonceWindowV1({lifetimeMilliseconds:121000});
 let at=0;for(let index=0;index<1190000;index++){if(window.admit("o|"+index,at)!=="fresh")throw Error("not fresh");if(index%10000===9999)at+=1000;}
 const began=performance.now();
 for(let index=0;index<20000;index++)window.admit("p|"+index,at);
 const perRequest=(performance.now()-began)/20000;
 expect(window.size).toBe(1200000);
 expect(window.admit("q|full",at)).toBe("full");
 expect(perRequest,"a full or nearly full table must not cost a scan (the old sweep cost 49 ms)").toBeLessThan(0.05);
 const later=window.admit("r|late",at+122000);
 expect(later).toBe("fresh");
 expect(window.size).toBeLessThan(10);
});
