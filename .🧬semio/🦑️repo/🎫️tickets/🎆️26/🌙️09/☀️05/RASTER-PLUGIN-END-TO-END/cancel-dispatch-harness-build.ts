import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
import {buildCancellation} from "./cancel-publication-race-candidate.ts";

const root=import.meta.dir,source=await buildCancellation();
const corpus=await Bun.file(new URL("./cancel-dispatch-cases.json",import.meta.url)).json();
const check=new Ajv2020().compile({type:"array",minItems:13,items:{type:"object",additionalProperties:false,required:["name","target","actor","instance","generation","outcome","cancel"],properties:{name:{type:"string"},target:{enum:["artifact","config","window","missing","pending-missing-meta","active","duplicate","handoff","pending"]},actor:{enum:["a","b"]},instance:{type:"integer"},generation:{type:"integer"},outcome:{enum:["published","fault","null"]},cancel:{enum:[0,1]}}}});
assert(check(corpus));
const db=new Database(":memory:");db.run("create table cases (name text,target text,actor text,instance integer,generation integer,outcome text,cancel integer)");const insert=db.prepare("insert into cases values (?,?,?,?,?,?,?)");for(const row of corpus)insert.run(row.name,row.target,row.actor,row.instance,row.generation,row.outcome,row.cancel);
const bad=db.query(`select name from cases where outcome != case when target in ('missing','pending-missing-meta') then 'null' when actor!='a' or instance!=1 or generation!=7 then 'fault' when target in ('artifact','config','window') then 'published' else 'null' end or cancel != case when target in ('active','pending') and actor='a' and instance=1 and generation=7 then 1 else 0 end`).all();assert.deepEqual(bad,[]);db.close();
const extract=(body:string,start:string)=>{const index=body.indexOf(start);assert(index>=0);const open=body.indexOf("{",index);let depth=0;for(let i=open;i<body.length;i++){if(body[i]==="{")depth++;if(body[i]==="}"&&--depth===0)return body.slice(index,i+1);}throw Error("unclosed function")};
const method=(body:string)=>`impl<A:ArtifactApp> ToolOperations<A>{\n${extract(body,"pub async fn dispatch_operation_cancellation(")}\n}`;
const helper=(body:string,name:string)=>extract(body,`fn ${name}(`);
const rows=corpus.map((row:any)=>`Case{name:${JSON.stringify(row.name)},target:${JSON.stringify(row.target)},actor:${JSON.stringify(row.actor)},instance:${row.instance},generation:${row.generation},outcome:${JSON.stringify(row.outcome)},cancel:${row.cancel}}`).join(",\n");
const template=await Bun.file(new URL("./cancel-dispatch-harness.rs",import.meta.url)).text();
for(const [name,body,helperName] of [["red",source.original,"operation_already_finished_fault"],["green",source.green,"cancellation_publication_won_output"]]){const built=template.replace("__METHOD__",method(body)).replace("__HELPER__",helper(body,helperName)).replace("__CASES__",rows);await Bun.write(`${root}/🗑️generated/cancel-dispatch-${name}.rs`,built);console.log(name,new Bun.CryptoHasher("sha256").update(built).digest("hex"));}
console.log(`AJV + SQLite independently checked ${corpus.length} vectors`);
