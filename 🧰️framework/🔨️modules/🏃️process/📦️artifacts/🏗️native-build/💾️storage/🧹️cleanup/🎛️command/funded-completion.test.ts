import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-completion.json";

test.each(cases)("$case",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requirePersistentNativeFundedRetirementCompletionV1");
 if(!owner)throw Error("Funded completion owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return requirePersistentNativeFundedRetirementCompletionV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token={},custody={},cleanup={},request={directory:"/child"},enrollment={},intent={phase:"absent",claim:null},scope={cleanup,enrollment,request,intent,custody},completions=new WeakMap([[token,scope]]);let checks=0,reads=0;
 const ports={persistentFundedRetirementCompletions:completions,loadFundedRetirementV1:async()=>{},checkAcceptedPhysicalCleanupV1:(actual:unknown)=>{expect(actual).toBe(enrollment);},requirePersistentNativeSuccessfulChildRetirementV1:(...args:unknown[])=>{checks++;expect(args).toEqual([custody,cleanup,enrollment,request]);if(["close","open","borrowed","writer"].includes(row.fault))throw Error(row.fault);},lstatSync:(path:string)=>row.fault==="present"&&path===request.directory?{}:undefined,fundedRetirementProtocolV1:{quarantineSuffix:".quarantine"},readFundedRetirementIntentV1:async(actual:unknown,check:Function)=>{reads++;expect(actual).toBe(request);check();return row.fault==="intent"?{...intent,phase:"prepared"}:intent;},nativeCreatorClaimAbsentV1:async()=>true,isDeepStrictEqual:(a:unknown,b:unknown)=>JSON.stringify(a)===JSON.stringify(b)};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1='none' then 1 else 0 end completed").get(row.fault) as {completed:number};expect(oracle.completed).toBe(row.completed);
 const operation=()=>run(row.fault==="unissued"?{}:token,cleanup,enrollment,request);
 if(row.completed)await expect(operation()).resolves.toBeUndefined();else await expect(operation()).rejects.toThrow();
 if(["close","open","borrowed","writer"].includes(row.fault)){expect(checks).toBe(1);expect(reads).toBe(0);}if(row.fault==="none"){expect(checks).toBeGreaterThanOrEqual(2);expect(reads).toBe(1);}
});
