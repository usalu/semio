import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import ts from "typescript";
import cases from "./🔣️fresh.json" with {type:"json"};

test.each(cases)("fresh funded retirement: $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="preparePersistentFundedRetirementV1");if(!owner)throw Error("Mounted funded publisher missing");
 const js=ts.transpileModule(owner.getText(source)+";return preparePersistentFundedRetirementV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,parent={},cleanup={},enrollment={},request={directory:"/child"},custody={control:{}},receiver={guard:{},options:{leaseDirectory:"/lease"}},record={bytes:Buffer.from("receipt")},claim={},staged={publication:{receiptSha256:"a"}},events:string[]=[];
 const ports={readNativeStorageChildRetirementAllocationV1:()=>{if(row.failure==="allocation")throw Error("allocation");return {id:"a"};},captureRecoveredNativeCreatorClaimWitnessV1:async()=>{if(row.failure==="claim")throw Error("claim");return {};},capturePersistentFundedRetirementRosterV1:()=>[],requirePersistentFundedRetirementProjectedPathsV1:()=>{},classifyPersistentFundedRetirementRosterV1:()=>"fixed.dmg",createHash,publishFundedRetirementIntentV1:async()=>{events.push("publish");if(row.failure==="publish")throw Error("publish");},continuePersistentFundedRetirementV1:async(i:object)=>{events.push("physical");if(row.failure==="physical")throw Error("physical");return {...i,phase:"absent"};},acceptResourceLeaseDescendantCleanupV1:()=>{events.push("loan");if(row.failure==="loan")throw Error("loan");return {};}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1='none' then 1 else 0 end accepted").get(row.failure) as {accepted:number};
 const work=run(parent,receiver,custody,cleanup,enrollment,request,claim,staged,record,()=>{});if(oracle.accepted){const result=await work;expect(result.intent.phase).toBe("absent");expect(events).toEqual(["publish","physical","loan"]);}else{await expect(work).rejects.toThrow();expect(events.indexOf("physical")<0||events.indexOf("publish")<events.indexOf("physical")).toBe(true);}
});
