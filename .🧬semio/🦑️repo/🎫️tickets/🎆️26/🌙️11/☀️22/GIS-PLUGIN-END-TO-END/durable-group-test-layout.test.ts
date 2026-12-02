import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFileSync,existsSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "./durable-group-test-layout-fixture.json" with {type:"json"};
test("durable test modules preserve each original law body and are admitted only when selected",()=>{
 const base=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group"),db=new Database(":memory:");try{
 const oracle=db.query("select json_extract(value,'$.target') target,json_extract(value,'$.sha256') sha,json_extract(value,'$.tests') tests from json_each(?)").all(JSON.stringify(fixture.cases)) as {target:string;sha:string;tests:number}[];
 for(let i=0;i<fixture.cases.length;i++){const row=fixture.cases[i]!,source=readFileSync(resolve(base,row.source),"utf8"),target=resolve(base,oracle[i]!.target);expect(existsSync(target)).toBe(true);const body=readFileSync(target,"utf8");expect(createHash("sha256").update(row.module==="finite_controlled_work_law"?body.replaceAll("../🔣️finite-controlled-work.json","🧪️tests/🔣️finite-controlled-work.json"):body).digest("hex")).toBe(oracle[i]!.sha);expect((body.match(/#\[test\]/gu)??[]).length).toBe(oracle[i]!.tests);expect(source).toContain("mod "+row.module+";");if(row.module==="finite_controlled_work_law")expect(existsSync(resolve(target,"../../🔣️finite-controlled-work.json"))).toBe(true);}
 const root=readFileSync(resolve(base,"🦀️.rs"),"utf8");expect(root).toMatch(/#\[cfg\(feature\s*=\s*"durable-group-testing"\)\]\s*#\[path\s*=\s*"🪪️three-member-decision-operations-codecs-and-testing\/🦀️.rs"\]/u);
 }finally{db.close();}
});
