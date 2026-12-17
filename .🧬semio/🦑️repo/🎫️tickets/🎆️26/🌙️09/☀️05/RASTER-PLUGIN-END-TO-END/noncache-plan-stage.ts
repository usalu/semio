import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧮️task-model/🟦️.ts";
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
const original=await Bun.file(path).text();assert.equal(sha(original),"97cfdbf8246e1200dfd0b562e5a2a2ddf56f50128d71a8ce947d8bd4fc7e0d17");
const anchor="/** 🪜️ Projects a plan into the neutral dry-run graph";
const helper=`/** 🫥️ Recognizes only complete, explicit non-cacheable finite plans; this is not execution authority. */
export function explicitlyNoncacheablePlanV1(plan:BuildTaskPlanV1):boolean{
 const entries=Object.entries(plan.tasks);
 if(entries.length===0||plan.selected.length===0||plan.selected.some(id=>!Object.hasOwn(plan.tasks,id)))return false;
 return entries.every(([id,task])=>task.id===id&&task.definition.cache===false&&!task.definition.continuous&&task.dependencies.every(dependency=>Object.hasOwn(plan.tasks,dependency))&&!buildCacheDecisionV1(task,false).cache);
}

`;
assert.equal(original.split(anchor).length,2);const candidate=original.replace(anchor,helper+anchor);
await Bun.write(new URL("./🗑️generated/noncache-plan.patch",import.meta.url),createTwoFilesPatch(path,path,original,candidate,"baseline","candidate"));
const rows=await Bun.file(new URL("./noncache-plan.fixture.json",import.meta.url)).json();const schema={type:"array",minItems:8,items:{type:"object",additionalProperties:false,required:["name","selected","tasks","safe"],properties:{name:{type:"string"},selected:{type:"array",items:{type:"string"}},safe:{type:"boolean"},tasks:{type:"array",items:{type:"object",additionalProperties:false,required:["id","cache","kind","deps"],properties:{id:{type:"string"},cache:{type:["boolean","null"]},kind:{enum:["run","noop"]},deps:{type:"array",items:{type:"string"}},continuous:{type:"boolean"}}}}}}};assert(new Ajv2020().compile(schema)(rows));
const db=new Database(":memory:");db.run("create table task(caseid text,id text,cache integer,kind text,continuous integer)");db.run("create table selected(caseid text,id text)");db.run("create table dep(caseid text,id text,target text)");for(const r of rows){for(const x of r.tasks){db.run("insert into task values(?,?,?,?,?)",[r.name,x.id,x.cache===null?null:+x.cache,x.kind,+(x.continuous??false)]);for(const d of x.deps)db.run("insert into dep values(?,?,?)",[r.name,x.id,d])}for(const id of r.selected)db.run("insert into selected values(?,?)",[r.name,id]);}
const query=db.query(`select exists(select 1 from task where caseid=$c) and exists(select 1 from selected where caseid=$c) and not exists(select 1 from selected s where s.caseid=$c and not exists(select 1 from task t where t.caseid=s.caseid and t.id=s.id)) and not exists(select 1 from task t where t.caseid=$c and (t.cache is not 0 or t.kind='noop' or t.continuous!=0)) and not exists(select 1 from dep d where d.caseid=$c and not exists(select 1 from task t where t.caseid=d.caseid and t.id=d.target)) as safe`);for(const r of rows)assert.equal(Boolean((query.get({$c:r.name}) as {safe:number}).safe),r.safe,r.name);db.close();
console.log(JSON.stringify({base:sha(original),candidate:sha(candidate),modelCases:rows.length,scope:"candidate not executed or wired"}));
