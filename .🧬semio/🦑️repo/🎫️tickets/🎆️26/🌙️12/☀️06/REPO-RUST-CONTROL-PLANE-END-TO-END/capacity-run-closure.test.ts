import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {pathToFileURL} from "node:url";
import {join} from "node:path";
import cases from "./capacity-run-closure.json" with {type:"json"};

test("capacity routing retains the inherited nested-command closure",async()=>{
 const path=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🧩️host-closure/🟦️.ts"),{sealedKernelClosureKindsV1}=await import(pathToFileURL(path).href),db=new Database(":memory:"),independent=db.query("SELECT CASE WHEN ?1 = 'capacity' THEN 'all' ELSE 'unexpected' END AS result");
 for(const row of cases){const actual=sealedKernelClosureKindsV1(row.argv,{});expect(actual,row.id).toEqual(row.want);expect(actual.join(","),row.id).toBe((independent.get(row.argv[1]) as {result:string}).result);}
 db.close();
});
