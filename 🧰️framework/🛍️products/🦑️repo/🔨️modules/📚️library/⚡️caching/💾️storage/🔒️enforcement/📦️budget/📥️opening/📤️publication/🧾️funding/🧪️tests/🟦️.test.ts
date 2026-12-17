import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import vectors from "./🔣️.json" with {type:"json"};
import {repositoryDependencyBootstrapFundingV1} from "../🟦️.ts";


for(const row of vectors.cases)test(`bootstrap retirement failure reports ${row.id} roots and measured funding`,async()=>{
 const original=Object.assign(Error("foreign binding"),{code:"foreign"}),db=new Database(":memory:"),calls:string[]=[];
 try{const run=repositoryDependencyBootstrapFundingV1({observe:async()=>{calls.push("observe");return{bytes:101,maximumBytes:100};},measure:async()=>{calls.push("measure");} },async()=>{calls.push("retire");throw original;},2,row,new AbortController().signal);
 const error=await run().catch(error=>error);const oracle=db.query("select case when ?1=?2 then 'same' else 'distinct' end relation, case when ?3=?1 then 'repository' when ?3=?2 then 'original' else 'other' end source").get(row.repositoryRoot,row.originalRoot,row.sourceRoot) as {relation:string;source:string};
 expect(error.cause).toBe(original);expect(error.code).toBe("foreign");expect(error.message).toContain(`roots=${oracle.relation} source=${oracle.source}`);expect(error.message).toContain("observed=101 maximum=100");expect(error.message).toContain('foreign binding');expect(calls).toEqual(["observe","retire"]);
 }finally{db.close();}
});

test("successful funding and rejected hard measurement retain their workflow",async()=>{
 const roots={repositoryRoot:"/r",originalRoot:"/r",sourceRoot:"/r"},calls:string[]=[],failure=Error("over limit"),values=[{bytes:120,maximumBytes:100},{bytes:101,maximumBytes:100}];
 const run=repositoryDependencyBootstrapFundingV1({observe:async()=>{calls.push("observe");return values.shift()!;},measure:async()=>{calls.push("measure");throw failure;}},async()=>{calls.push("retire");return true;},1,roots,new AbortController().signal);
 const error=await run().catch(error=>error);expect(error.cause).toBe(failure);expect(error.message).toContain("stage=measure");expect(error.message).toContain("observed=101 maximum=100");expect(calls).toEqual(["observe","retire","observe","measure"]);
});

test("aborted retirement keeps the exact cancellation error",async()=>{
 const signal=new AbortController(),failure=Error("cancel"),roots={repositoryRoot:"/r",originalRoot:"/r",sourceRoot:"/r"};
 const run=repositoryDependencyBootstrapFundingV1({observe:async()=>({bytes:2,maximumBytes:1}),measure:async()=>{}},async()=>{signal.abort(failure);throw failure;},1,roots,signal.signal);
 expect(await run().catch(error=>error)).toBe(failure);
});

test("hard refusal uses the actual later measured usage when it changed",async()=>{
 const row={version:1,purpose:"current-artifact-funding-usage",allocation:"a",bytes:103,maximumBytes:100,authority:false},failure=Error("over limit",{cause:row}),roots={repositoryRoot:"/r",originalRoot:"/r",sourceRoot:"/r"};
 const run=repositoryDependencyBootstrapFundingV1({observe:async()=>({bytes:101,maximumBytes:100}),measure:async()=>{throw failure;}},async()=>false,1,roots,new AbortController().signal);
 const error=await run().catch(error=>error);expect(error.cause).toBe(failure);expect(error.message).toContain("observation=refusal observed=103 maximum=100");
});

test("diagnostics bound long roots and causes without replacing the underlying error",async()=>{
 const root="/"+"😀".repeat(400),failure=Error("x".repeat(3000)),roots={repositoryRoot:root,originalRoot:root,sourceRoot:root};
 const run=repositoryDependencyBootstrapFundingV1({observe:async()=>({bytes:2,maximumBytes:1}),measure:async()=>{}},async()=>{throw failure;},1,roots,new AbortController().signal);
 const error=await run().catch(error=>error);expect(error.cause).toBe(failure);expect(Array.from(error.message).length).toBeLessThan(1000);expect(error.message).toContain("observed=2 maximum=1");
});
