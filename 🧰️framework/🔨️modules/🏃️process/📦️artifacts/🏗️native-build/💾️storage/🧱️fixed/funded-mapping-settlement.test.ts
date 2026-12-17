import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-mapping-settlement.json";

test.each(cases)("$case", async row => {
 const storage=ts.createSourceFile("storage.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fixed=ts.createSourceFile("fixed.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const storageNames=["settleEnteredNativeStorageFundedChildV1","requireSettledNativeStorageFundedChildV1"],nodes=storage.statements.filter(node=>ts.isFunctionDeclaration(node)&&storageNames.includes(node.name?.text??""));const finish=fixed.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="finishFixedMountedFundingV1");if(nodes.length!==2||!finish)throw Error("Funded terminal owners missing");
 const emit=ts.transpileModule(nodes.map(node=>node.getText(storage).replace(/^export /u,"")).join("\n")+"\n"+finish.getText(fixed)+";return {settleEnteredNativeStorageFundedChildV1,requireSettledNativeStorageFundedChildV1,finishFixedMountedFundingV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const enrollment={},owner={},request={allocation:"x"},physical={},cleanup={},mapping={},parent={root:"/parent"},events:string[]=[],sourceScope={allocation:{child:request}},scope={request,enrollment,source:sourceScope,cleanup,physical,work:Promise.resolve(),entered:true,ordinaryJoined:true,failed:true} as Record<string,any>,fundedChildEnrollments=new WeakMap([[enrollment,scope]]),fundedChildScopes=new Set([scope]);
 const file={dev:1,ino:2,size:3},facts={file,mapping:"mapping"},receiver={facts,owner:{},image:parent},mountedToken={},birth={mounted:{token:mountedToken},mountedParent:mountedToken,enrollment,retirement:owner,mapping},frame={disposable:birth,receiver,facts,owner:receiver.owner,live:true};
 const ports:Record<string,any>={fundedChildEnrollments,fundedChildScopes,checkAcceptedPhysicalCleanupV1:()=>{},requireNativeStorageFailedBirthRetirementV1:(actual:unknown)=>{if(actual!==owner)throw Error("foreign retired owner");},nativeStorageEnteredCleanupDecisionV1:()=>true,withAcceptedPhysicalCleanupOperationV1:async(_e:unknown,run:Function)=>run(),retireNativeStorageChildChargeV1:async()=>{events.push("journal");if(row.fault==="journal")throw Error("journal uncertain");events.push("parent-reader-closed");},requireNativeStorageMappingCleanupWriterV1:(actual:unknown)=>{expect(actual).toBe(mapping);events.push("mapping-proof");},releaseNativeStorageMappingWriterV1:async(actual:unknown)=>{expect(actual).toBe(mapping);events.push("release");if(row.fault==="release")throw Error("release uncertain");}};
 using db=new Database(":memory:");
 const expected=db.query("select case when ?1='none' then 'closed' else 'retained' end outcome").get(row.fault) as {outcome:string};expect(expected.outcome).toBe(row.outcome);
 const run=new Function(...Object.keys(ports),emit)(...Object.values(ports));
 const operation=async()=>{if(row.fault!=="before")await run.settleEnteredNativeStorageFundedChildV1(enrollment,owner);await run.finishFixedMountedFundingV1(frame,enrollment,row.fault==="foreign"?{}:owner,parent,{leaseDirectory:"/lease"});};
 if(row.outcome==="closed")await operation();else await expect(operation()).rejects.toThrow();
 expect(Boolean(birth.mapping)).toBe(row.outcome!=="closed");expect(events.includes("release")).toBe(row.fault==="none"||row.fault==="release");if(row.outcome==="closed")expect(events).toEqual(["journal","parent-reader-closed","mapping-proof","release"]);
});
