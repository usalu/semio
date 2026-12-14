import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {declareV1,judgeStalenessV1} from "../../../../../../🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts";
import cases from "./cut-roots.json" with {type:"json"};
const sha=(s:string)=>createHash("sha256").update(s).digest("hex");
test("explicit cut roots reach only their transitive producers",async()=>{
 const keys=["a","b","c","d"],edges=[["a","b"],["b","c"]],db=new Database(":memory:");
 db.run("CREATE TABLE edges (consumer TEXT, producer TEXT)");for(const [a,b] of edges)db.run("INSERT INTO edges VALUES (?,?)",[a,b]);
 try{for(const row of cases){
  const entries=keys.map(key=>({key,storedAt:1,refs:[],declaration:declareV1({kind:"rust-unit",self:sha(key),toolchain:sha("tool"),sources:[],externs:[],units:edges.filter(([a])=>a===key).map(([,b])=>sha(b!))})}));
  const result=await judgeStalenessV1(entries,{now:100,graceMilliseconds:0,digest:async()=>null,roots:new Set([row.root])});
  const actual=[...result].filter(([,v])=>v.state==="live").map(([key])=>key).sort();
  const oracle=(db.query("WITH RECURSIVE reach(k) AS (SELECT ?1 WHERE ?1 IN (\x27a\x27,\x27b\x27,\x27c\x27,\x27d\x27) UNION SELECT producer FROM edges JOIN reach ON consumer=k) SELECT k FROM reach ORDER BY k").all(row.root) as {k:string}[]).map(x=>x.k);
  expect(actual).toEqual(row.expected);expect(actual).toEqual(oracle);
 }}finally{db.close();}
});
