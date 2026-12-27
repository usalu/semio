import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./🔣️finish.json" with {type:"json"};

test.each(cases)("funded finish: $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="finishPersistentNativeFundedChildV1");if(!owner)throw Error("Mounted funded finish missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return finishPersistentNativeFundedChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,token={},parent={},cleanup={},enrollment={},request={directory:"/child"},options={directory:"/child",leaseDirectory:"/lease",filesystemBytes:10,maximumPhysicalBytes:20},intent={phase:"absent",request},loan={},scope={parent,options,cleanup,enrollment,request,intent,loan},scopes=new WeakMap([[token,scope]]),events:string[]=[];
 const ports={loadFundedRetirementV1:async()=>{},persistentFundedRetirementCompletions:scopes,requireNativeStorageSettledChildRetirementV1:()=>{if(row.kind==="unsettled")throw Error("unsettled");},withAcceptedResourceLeaseCleanupRetirementWriterV1:async(_l:unknown,run:Function)=>run({}),requireAcceptedResourceLeaseCleanupWriterV1:()=>{},requireArtifactDescriptorClosureV1:()=>{},fundedRetirementProtocolV1:{recordSuffix:".funded-retire.json",pendingSuffix:".funded-retire.json.pending",quarantineSuffix:".funded-retired"},lstatSync:(p:string)=>p.endsWith(".funded-retire.json")?(row.kind==="missing"?undefined:{}):p.endsWith(".pending")&&row.kind==="pending"?{}:undefined,finishFundedRetirementIntentV1:async()=>{events.push("finish");},syncNativeSiblingParentDirectoryV1:async()=>{events.push("sync");}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1 in ('valid','missing') then 1 else 0 end accepted").get(row.kind) as {accepted:number};
 const work=run(parent,options,cleanup,enrollment,request,row.kind==="foreign"?{}:token);if(oracle.accepted){await work;expect(scopes.has(token)).toBe(false);expect(events).toContain(row.kind==="missing"?"sync":"finish");}else await expect(work).rejects.toThrow();
});
