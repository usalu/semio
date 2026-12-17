import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{resolve}from"node:path";
import{loadProductFunctionsV1}from"../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from"./cold-admission.json"with{type:"json"};

test("cold dependency admission loads the received owner only for an overlay",async()=>{
 using database=new Database(":memory:");const oracle=database.query("select case when ?1 = ?2 then 0 else 1 end imports, case when ?1 = ?2 or ?3 = 0 then 1 else 0 end provision");
 for(const row of fixture.cases){
  let imports=0,checked:unknown;const invocation={capabilities:{workspace:row.workspace}};
  const{admitRootEarlyPlaygroundDependenciesV1}=await loadProductFunctionsV1(new URL("../../🚪️entry/📌️early.ts",import.meta.url),["admitRootEarlyPlaygroundDependenciesV1"],{resolve,readNativeCallerAuthorityV1:(capabilities:{workspace:string})=>({repositoryRoot:capabilities.workspace}),loadReceivedPlaygroundEntryV1:async()=>{imports++;return{admitRootReceivedPlaygroundDependenciesV1:(value:unknown)=>{checked=value;return row.admitted;}};}});
  const admitted=await admitRootEarlyPlaygroundDependenciesV1(row.root,invocation),expected=oracle.get(row.root,row.workspace,row.admitted?1:0)as{imports:number;provision:number};
  expect(imports,row.id).toBe(row.imports);expect(imports).toBe(expected.imports);expect(!admitted).toBe(row.provision);expect(Number(!admitted)).toBe(expected.provision);if(imports)expect(checked).toBe(invocation);
 }
});
