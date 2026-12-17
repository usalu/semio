import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import cases from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {bookSpliceMegabytesV1,spliceOwnerRowsV1,walkOwnerFullV1} from "../🟦️.ts";

type CaseV1=(typeof cases)[number]&{rootsBefore?:string[];withoutEdges?:string[]};
type WorldV1=Record<string,{fact:string;children:string[]}>;
const lookup=(world:WorldV1)=>(key:string)=>world[key];
const sorted=(rows:ReadonlyMap<string,string>)=>Object.fromEntries([...rows].sort(([a],[b])=>a<b?-1:1));

function splice(c:CaseV1){
 const before=walkOwnerFullV1(c.rootsBefore??c.roots,lookup(c.before as WorldV1)),edges=new Map(before.edges);
 for(const key of c.withoutEdges??[])edges.delete(key);
 const after=c.after as WorldV1,stale=new Set([...before.rows].filter(([key,fact])=>after[key]?.fact!==fact).map(([key])=>key));
 let observed=0;
 const result=spliceOwnerRowsV1({roots:c.roots,prior:{rows:before.rows,edges},stale,observe:key=>{observed++;return after[key];}});
 return {result,observed,full:walkOwnerFullV1(c.roots,lookup(after))};
}

test("the fixture follows the schema",()=>{
 for(const c of cases)expect([c.name,validateJsonSchemaSubset({...schema,$ref:"#/$defs/Case"} as never,c)]).toEqual([c.name,[]]);
});

test("a splice equals a full rediscovery and observes only the changed keys",()=>{
 for(const c of cases as CaseV1[]){
  const {result,observed,full}=splice(c);
  expect([c.name,sorted(result.rows),sorted(result.edges as never)]).toEqual([c.name,sorted(full.rows),sorted(full.edges as never)]);
  expect([c.name,result.kind,observed]).toEqual([c.name,c.expect.kind,c.expect.observed]);
  expect([c.name,result.observed]).toEqual([c.name,observed]);
 }
});

test("an unprovable prior is walked in full, never spliced",()=>{
 const c=(cases as CaseV1[]).find(row=>row.withoutEdges)!;
 const {result,full}=splice(c);
 expect([result.kind,result.observed]).toEqual(["full",full.observed]);
});

test("the splice agrees with an independent Python implementation",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle/🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.status).toBe(0);
 const oracle=JSON.parse(run.stdout) as {name:string;kind:string;observed:number;rows:Record<string,string>}[];
 expect(oracle.length).toBe(cases.length);
 for(const [index,c] of (cases as CaseV1[]).entries()){
  const {result,observed}=splice(c),want=oracle[index]!;
  expect([c.name,result.kind,observed,sorted(result.rows)]).toEqual([want.name,want.kind,want.observed,want.rows]);
 }
});

test("the booking grows with the changed keys, is bounded by the full walk and is never below the floor",()=>{
 const full=4608,limits=schema.$defs.Limits.const;
 expect(bookSpliceMegabytesV1(0,full)).toBe(limits.fixedMegabytes);
 let last=0;
 for(const changed of [0,1,10,1000,100000,10000000]){
  const book=bookSpliceMegabytesV1(changed,full);
  expect(book).toBeGreaterThanOrEqual(last);expect(book).toBeLessThanOrEqual(full);last=book;
 }
 expect(bookSpliceMegabytesV1(10000000,full)).toBe(full);
 expect(bookSpliceMegabytesV1(1000,full)).toBeGreaterThanOrEqual(limits.fixedMegabytes+Math.ceil(1000*limits.rowBytes/1048576));
});
