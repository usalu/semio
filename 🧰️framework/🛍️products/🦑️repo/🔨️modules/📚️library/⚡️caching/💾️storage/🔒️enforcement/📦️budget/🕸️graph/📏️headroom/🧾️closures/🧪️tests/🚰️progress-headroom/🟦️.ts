import {expect,test} from "bun:test";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";

test("image headroom counts superseded progress before selection retirement",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("closure.ts",source,ts.ScriptTarget.Latest,true),node=ast.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="retireOptionalGroupsAndSelectionsV1");
 if(!node)throw Error("headroom function required");
 const code=ts.transpileModule(node.getText(ast),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  let available=row.available;const calls:string[]=[],custody={kind:"kernel-ex",control:{signal:{aborted:false}}},image={root:"image",filesystemBytes:1000};
  const ports={retireOptionalGroupsHeadroomV1:async()=>{calls.push("groups");return {retiredBytes:row.groupBytes,retiredFiles:1};},nativeImageFreshSpaceV1:async()=>({bavail:available,bsize:1}),retireProgressHeadroomV1:async()=>{calls.push("progress");available+=row.progressBytes;return {retiredBytes:row.progressBytes,retiredFiles:1};},retireSelectionsHeadroomV1:async()=>{calls.push("selections");return {retiredBytes:row.selectionBytes,retiredFiles:1};}};
  const run=Function(...Object.keys(ports),code+";return retireOptionalGroupsAndSelectionsV1")(...Object.values(ports));
  const answer=await run(image,custody,{minimumAvailableBytes:row.target});
  const oracle=db.query("select ?1 + case when ?2 < ?3 then ?4 else 0 end + case when ?2 < ?3 and ?2+?4 < ?3 then ?5 else 0 end bytes").get(row.groupBytes,row.available,row.target,row.progressBytes,row.selectionBytes) as {bytes:number};
  expect(answer.retiredBytes,row.id).toBe(oracle.bytes);expect(answer.retiredBytes,row.id).toBe(row.expectedBytes);expect(calls,row.id).toEqual(row.expectedCalls);
 }}finally{db.close();}
});

test("progress retirement retains the original exclusive image and scoped writer",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("closure.ts",source,ts.ScriptTarget.Latest,true),node=ast.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="retireProgressHeadroomV1");
 if(!node)throw Error("progress custody function required");
 const code=ts.transpileModule(node.getText(ast),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,events:string[]=[],control={signal:{aborted:false},publish:async()=>{events.push("progress");},yieldContinuation:async()=>{}},image={root:"image"},custody={kind:"kernel-ex",control};
 const ports={requireCurrentGraphClosureImplementationV1:()=>events.push("implementation"),requireNativePlatformImageWriterV1:(a:unknown,b:unknown)=>{expect(a).toBe(image);expect(b).toBe(custody);events.push("image");},requireRepositoryBuildGraphMaintenanceImageV1:(a:unknown,b:unknown)=>{expect(a).toBe(image);expect(b).toBe(custody);events.push("maintenance");},checkResourceLeaseControl:(a:unknown)=>expect(a).toBe(control),withRepositoryBuildGraphMaintenanceWriterV1:async(a:unknown,b:unknown,key:unknown,body:()=>Promise<number>)=>{expect(a).toBe(image);expect(b).toBe(custody);expect(key).toEqual({kind:"selection",identity:"scope"});events.push("writer");return {acquired:true,value:await body()};},retireSupersededBuildGraphProgressV1:async(root:string,port:any,scan:any)=>{expect(root).toBe("image");await scan.progress();expect(await port.hold("selection","scope",async()=>7)).toEqual({held:true,value:7});return {retiredBytes:64,retiredFiles:2};}};
 const run=Function(...Object.keys(ports),code+";return retireProgressHeadroomV1")(...Object.values(ports));
 expect(await run(image,custody)).toEqual({retiredBytes:64,retiredFiles:2});expect(events).toEqual(["implementation","image","maintenance","progress","writer"]);
});

test("the real headroom entry refuses a fabricated image and maintenance token",async()=>{
 const {retireBuildGraphOptionalGroupsHeadroomV1}=await import("../../🟦️.ts");
 await expect(retireBuildGraphOptionalGroupsHeadroomV1({root:"/not-an-image"} as never,{kind:"kernel-ex",control:{signal:{aborted:false}}} as never,{minimumAvailableBytes:1})).rejects.toThrow();
});
