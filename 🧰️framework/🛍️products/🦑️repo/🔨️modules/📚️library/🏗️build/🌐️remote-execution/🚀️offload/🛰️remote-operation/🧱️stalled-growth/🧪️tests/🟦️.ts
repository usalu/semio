/** 🧱️ Law: a lent job whose unit waits for memory that its booking cannot get ends after the second report with the unit, its need and the booking; a wait on a full machine is never ended.
 * @see ../🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {stalledGrowthV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type End={ends:number;unit:string;predicted:number;grant:number}|null;
const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}),model=JSON.parse(run.stdout||"{}") as Record<string,End>;

test("the model answers every case as the table states it",()=>{
 expect(run.stderr).toBe("");
 for(const item of fixture.cases)expect(model[item.id]?.ends??null,item.id).toBe(item.ends);
});

for(const item of fixture.cases)for(const pieces of [1,7])test(`${item.id}, in pieces of ${pieces===1?"whole lines":"few characters"}`,()=>{
 const watch=stalledGrowthV1(),wanted=model[item.id]!;
 let ended:number|null=null,answers=0;
 for(const [at,line] of item.lines.entries()){
  const parts=pieces===1?[line]:line.match(/[\s\S]{1,7}/gu)!;
  for(const part of parts)if(watch.push(part)){answers++;ended??=at+1;}
 }
 expect([ended,answers]).toEqual([item.ends,item.ends===null?0:1]);
 const said=watch.said();
 if(wanted===null){expect(said).toBeUndefined();return;}
 for(const text of [said!.en,said!.de]){expect(text).toContain(wanted.unit);expect(text).toContain(`${wanted.predicted} MB`);expect(text).toContain(`${wanted.grant} MB`);expect(text).toContain(`--memory=${wanted.predicted}`);expect(text).not.toContain("{");}
 expect(said!.en).not.toBe(said!.de);
});
