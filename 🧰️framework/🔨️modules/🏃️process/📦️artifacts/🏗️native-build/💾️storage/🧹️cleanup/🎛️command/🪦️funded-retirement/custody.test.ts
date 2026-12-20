import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./🔣️custody.json" with {type:"json"};

test.each(cases)("funded retirement custody: $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withPersistentFundedRetirementCustodyV1");
 if(!owner)throw Error("Mounted funded retirement custody owner missing");
 const js=ts.transpileModule(owner.getText(source)+";return withPersistentFundedRetirementCustodyV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const parent={root:"/parent/m"},control={},cleanup={},enrollment={},request={directory:"/child",filesystemBytes:10,maximumPhysicalBytes:20},options={directory:"/child",leaseDirectory:"/lease",filesystemBytes:10,maximumPhysicalBytes:row.failure==="geometry"?21:20,control},facts={backing:{dev:1,ino:2,size:3},root:{dev:4}},receiver={image:parent,stage:row.failure==="parent"?"closed":"ready",guardOwner:{},facts,options},events:string[]=[];
 const ports={persistentReceivers:new Set([receiver]),checkResourceLeaseControl:()=>{},requireIssuedResourceControlRefinementV1:()=>{},withNativeImageBorrowerOperationV1:async(_owner:unknown,c:unknown,run:Function)=>run(c),persistentOptionsGuardV1:async()=>({release:()=>events.push("release-child")}),captureResourceLeaseWriterProofV1:()=>{if(row.failure==="capture")throw Error("capture");return{};},resourceLeasePathV1:()=>"/lease/resource",requireResourceLeaseWriterProofV1:()=>{if(row.failure==="writer")throw Error("writer");},verifyPersistentFacts:()=>{},readNativeStorageChildRetirementAllocationV1:()=>{if(row.failure==="allocation")throw Error("allocation");return {id:"a"};},acquireNativeStorageMappingWriterV1:async()=>({}),releaseNativeStorageMappingWriterV1:async()=>{events.push("release-mapping");},withNativeStorageMappingReadV1:async(_b:unknown,run:Function)=>{if(row.failure==="mapping")throw Error("mapping");return run(control);},requireNativeStorageMappingReadV1:()=>{}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");
 const oracle=db.query("select case when ?1='none' then 'ran' else 'refused' end verdict").get(row.failure) as {verdict:string};expect(oracle.verdict).toBe(row.expected);
 const action=run(parent,options,cleanup,enrollment,request,"committed",async()=>{events.push("body");if(row.failure==="body")throw Error("cancel");});
 if(row.expected==="ran")await action;else await expect(action).rejects.toThrow();
 expect(events.includes("body")).toBe(row.failure==="none"||row.failure==="body");if(!["parent","geometry"].includes(row.failure))expect(events).toContain("release-child");
});
