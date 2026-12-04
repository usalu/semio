import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import fixture from "./resume-freshness-fixture.json" with {type:"json"};
const {cargoFingerprintV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts"));

test("same-cut scheduler coalescing key cannot attest unlisted build-script environment on resume",()=>{
 const graph={directories:new Map([["fixture","fixture"]]),byDirectory:new Map([["fixture","fixture"]]),dependencies:new Map([["fixture",[]]]),reverse:new Map(),workspaces:new Map(),owners:new Map([["fixture","fixture"]])} as never,files=()=>[{name:"build.rs",bytes:Buffer.from(fixture.buildScript)}] as never,args=["cargo","--","build","-p","fixture"],root=resolve("."),db=new Database(":memory:");
 try{for(const row of fixture.cases){const before=cargoFingerprintV1(root,root,args,{CUSTOM_BUILD_FLAG:row.before},{graph,files}),after=cargoFingerprintV1(root,root,args,{CUSTOM_BUILD_FLAG:row.after},{graph,files}),oracle=db.query<{same:number},[string,string]>("select ?1 = ?2 same").get(row.before,row.after).same;expect(before.startsWith("unresolved:")).toBe(false);expect(before).toBe(after);expect(Boolean(oracle)).toBe(row.reusable);if(!row.reusable){const declared=(value:string)=>cargoFingerprintV1(root,root,args,{CUSTOM_BUILD_FLAG:value,SEMIO_CARGO_RUNTIME_INPUTS:"CUSTOM_BUILD_FLAG"},{graph,files});expect(declared(row.before)).not.toBe(declared(row.after));}}}finally{db.close();}
});
