import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {repositoryCommandKernelV1,repositoryCommandReadsGraphV1} from "../🟦️.ts";
import {parseBuildInvocationV1,resolveBuildInvocationV1} from "../../../🧭️invocation/🟦️.ts";
import rows from "./product-lane.json" with {type:"json"};
import policy from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧬️schema/🔣️.json" with {type:"json"};

test("exact product-lane selection stays graph-free and shares its closed selector",()=>{
 const ajv=new Ajv({strict:true}),valid=ajv.compile({type:"object",additionalProperties:false,required:["args","id","valid"],properties:{args:{type:"array",items:{type:"string"}},id:{type:"string"},valid:{type:"boolean"}}});
 const db=new Database(":memory:"),query=db.query("select json_array_length(?1)=2 and json_extract(?1,'$[0]')='cache' and json_extract(?1,'$[1]')=?2 and length(?3) between 1 and 12 and ?3 not glob '*[^a-z0-9]*' as valid");
 try{for(const row of rows){expect(valid(row)).toBe(true);expect(repositoryCommandKernelV1(row.args,{}).kind).toBe("cache-ledger");expect(repositoryCommandReadsGraphV1(row.args,{})).toBe(false);const observed=row.args.length===2&&new RegExp(policy.$defs.ProductLaneRetirement.const.idPattern,"u").test(row.id);expect(observed).toBe(row.valid);expect(Boolean((query.get(JSON.stringify(row.args),policy.$defs.ProductLaneRetirement.const.command,row.id) as {valid:number}).valid)).toBe(row.valid);}}finally{db.close();}
 const parsed=parseBuildInvocationV1(["cache","retire-product-lane"],{});expect(resolveBuildInvocationV1(process.cwd(),parsed.args,{}).args).toEqual(parsed.args);
 const kernel=readFileSync(new URL("../../💾️cache/📋️ledger/🟦️.ts",import.meta.url),"utf8"),owner=readFileSync(new URL("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts",import.meta.url),"utf8");
 expect(kernel).toContain("withRequestedIssuedResourceControlV1(phaseControl");expect(kernel).toContain("runProductLaneRetireV1({repoRoot:root,invocation,control}");expect(owner).toContain("sameCallerCheckoutV1(invocation.capabilities,context.repoRoot)");expect(owner).toContain("retireRepositoryProductLaneIfQuiescentV1(invocation,control,id");
});
