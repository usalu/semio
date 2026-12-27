import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {isDeepStrictEqual} from "node:util";
import ts from "typescript";
import cases from "./🔣️completion.json" with {type:"json"};

test.each(cases)("funded completion proof: $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requirePersistentNativeFundedRetirementCompletionV1");if(!owner)throw Error("Mounted completion verifier missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return requirePersistentNativeFundedRetirementCompletionV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,token={},cleanup={},enrollment={},request={directory:"/child"},intent={phase:"absent",request,claim:row.kind==="missing-claim"?{}:null,roster:[{name:"",device:"1",inode:"2",mode:1}]},scope={cleanup,enrollment,request,intent},scopes=new WeakMap([[token,scope]]);
 const ports={loadFundedRetirementV1:async()=>{},lstatSync:(p:string)=>row.kind==="original"&&p==="/child"||row.kind==="quarantine"&&p==="/child.funded-retired"?{}:undefined,persistentFundedRetirementCompletions:scopes,checkAcceptedPhysicalCleanupV1:()=>{},readFundedRetirementIntentV1:async()=>row.kind==="changed"?{...intent,phase:"prepared"}:intent,isDeepStrictEqual,nativeCreatorClaimAbsentV1:async()=>row.kind!=="unexpected-claim",verifyRecoveredNativeCreatorClaimWitnessV1:async()=>{},fundedRetirementProtocolV1:{quarantineSuffix:".funded-retired"}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1 in ('valid','missing-claim') then 1 else 0 end accepted").get(row.kind) as {accepted:number};
 const work=run(row.kind==="foreign"?{}:token,cleanup,enrollment,request);if(oracle.accepted)await work;else await expect(work).rejects.toThrow();
});
