import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./hist-gate-cases.json";
import schema from "./hist-gate.schema.json";
import {rustGatePlannedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts";
import {rustPlanV1,readRustPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🔣️.json";
const limits=readRustPolicyV1({...policy,gate:{...policy.gate,maximumCrates:1,groupCrates:2,parallel:1,fanout:{...policy.gate.fanout,workers:2,rounds:1,overflow:"sequential"}}});
test("fixture matches independent schema",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
for(const c of cases)test(c.name,async()=>{
 const names=Array.from({length:7},(_,i)=>"crate"+i),graph={directories:new Map(names.map(x=>[x,"crates/"+x])),byDirectory:new Map(),dependencies:new Map(),reverse:new Map(),workspaces:new Map(names.map(x=>[x,"Cargo.toml"])),owners:new Map()},scope={touched:[names[0]],dependents:names.slice(1).map(crate=>({crate,depth:1,via:names[0]})),mode:"closure"},controller=new AbortController(),seen:number[]=[],attempts:number[]=[],verification:number[]=[];
 const expectedCases=rustPlanV1(graph as any,scope as any,undefined,limits).flatMap(g=>g.crates.map(crate=>JSON.stringify([g.workspace,g.family??null,crate]))).sort();if(c.mode==="missing")expectedCases.pop();
 const changeset={stage:{version:1,id:"evidence",lane:"agent",title:"",bases:{},deletes:[]},entries:[],bytes:new Map()};
 let error:unknown,result:any;
 try{result=await rustGatePlannedV1({root:process.cwd(),overlay:process.cwd(),changeset,language:"en"},{graph,scope,expectedCases,verify:async()=>{verification.push(1);if(c.mode==="stale"&&verification.length===2)throw Error("source drift")}},{
 known:()=>new Map(),environment:{},signal:controller.signal,
 fleet:async({group}:any)=>{attempts.push(group.id);seen.push(...group.crates.map((x:string)=>names.indexOf(x)));if(c.mode==="cancel"&&group.id===0)controller.abort();const failed=c.mode==="fail"&&group.id===0;return {kind:"done",worker:"fake",seconds:0,exitCode:failed?1:0,errors:failed?{[names[0]]:{code:"E",message:"bad"}}:{},built:group.crates,tail:""}}
 },limits)}catch(e){error=e}
 const db=new Database(":memory:");db.run("CREATE TABLE expected(id INTEGER PRIMARY KEY)");db.run("CREATE TABLE seen(id INTEGER)");for(let i=0;i<names.length;i++)db.run("INSERT INTO expected VALUES (?)",[i]);for(const id of seen)db.run("INSERT INTO seen VALUES (?)",[id]);const uncovered=(db.query("SELECT COUNT(*) AS n FROM expected WHERE id NOT IN (SELECT id FROM seen)").get() as any).n;db.close();
 expect(Boolean(result?.passed&&!error)).toBe(c.success);expect(verification.length).toBe(c.mode==="missing"?1:2);
 if(c.success){expect(uncovered).toBe(0);expect(new Set(attempts).size).toBe(result.coverage.completed.length);expect(result.coverage.planned.length).toBe(result.coverage.completed.length)}else if(c.mode==="fail"||c.mode==="cancel")expect(uncovered).toBeGreaterThan(0);
});
