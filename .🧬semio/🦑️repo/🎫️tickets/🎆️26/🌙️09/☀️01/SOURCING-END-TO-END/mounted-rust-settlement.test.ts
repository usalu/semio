import{expect,test}from"bun:test";
import Ajv from"ajv";
import{isAbsolute,resolve}from"node:path";
import{loadProductFunctionsV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🧬️schema/🪦️settlement.json"with{type:"json"};
import cases from"./mounted-rust-settlement.json"with{type:"json"};

test("closed settlement evidence matches independent schema validation",async()=>{
 const {readMountedRustSettlementV1}=await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🟦️.ts",import.meta.url),["readMountedRustSettlementV1"],{settlementSchema:schema,validateJsonSchemaSubset});
 const valid=new Ajv({strict:false}).compile({...schema,$schema:undefined});for(const row of cases.cases){expect(valid(row.value),row.name).toBe(row.valid);if(row.valid)expect(readMountedRustSettlementV1(row.value)).toEqual(row.value);else expect(()=>readMountedRustSettlementV1(row.value),row.name).toThrow();}
 const value=Object.defineProperty({},"version",{get(){throw Error("accessor must not run")},enumerable:true});expect(()=>readMountedRustSettlementV1(value)).toThrow("Plain settlement request fields required");
});

test("invalid path or evidence refuses before opening a lease or calling Native",async()=>{
 const calls:string[]=[];
 const {settleMissingMountedRepositoryRustV1}=await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🟦️.ts",import.meta.url),["settleMissingMountedRepositoryRustV1"],{process:{platform:"darwin"},isAbsolute,resolve,requireIssuedResourceControlInvocationV1:()=>calls.push("control"),checkResourceLeaseControl:()=>calls.push("check"),sameCallerCheckoutV1:()=>true,readNativeImageRetirementFileV1:()=>{calls.push("read");return{bytes:Buffer.from('{}')};},readMountedRustSettlementV1:()=>{throw Error("invalid proof");},requireNativeStorageRootCapabilityV1:()=>{calls.push("root");throw Error("unexpected");},withRepositoryCommandLeaseScopeV1:()=>{calls.push("lease");throw Error("unexpected");}});
 const context={root:"/repo",repoRoot:"/repo",invocation:{capabilities:{}},control:{}};
 await expect(settleMissingMountedRepositoryRustV1(context,"relative.json")).rejects.toThrow("Exact issued mounted Rust settlement required");expect(calls).toEqual(["control","check"]);calls.length=0;
 await expect(settleMissingMountedRepositoryRustV1(context,"/proof.json")).rejects.toThrow("invalid proof");expect(calls).toEqual(["control","check","read"]);
});
