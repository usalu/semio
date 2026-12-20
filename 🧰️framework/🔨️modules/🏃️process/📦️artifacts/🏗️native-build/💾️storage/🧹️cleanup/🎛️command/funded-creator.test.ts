import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-creator.json";
import recheck from "../../🍎️image/🪶️sparse/🧪️tests/grow-recheck.json";
import {nativeImageSparseGrowHostShortV1} from "../../🍎️image/🪶️sparse/🟦️.ts";

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="captureNativeImageBodyCommandV1");
 if(!owner)throw Error("Native creator owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return captureNativeImageBodyCommandV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],proof={},creatorControl={},writer={},claim={},request={directory:"/child",filesystemBytes:10,maximumPhysicalBytes:11};
 const birth={request,proof:writer,verifyMounted:async()=>{},stage:async(actual:unknown,control:unknown,check:()=>void)=>{expect([actual,control]).toEqual([writer,creatorControl]);check();events.push("stage");if(row.fault==="stage")throw Error("stage refused");return row.fault==="missing"?undefined:proof;}};
 const scope={parent:{disposable:birth},options:{...request,proof:writer,creatorControl,leaseDirectory:"/lease",cleanup:{}},directory:"/child",image:"/child/fixed.dmg",root:"/child/m",created:new Map<string,unknown>(),createAttempt:false} as Record<string,any>;
 const ports={scopeOf:()=>scope,accepted:(_scope:unknown,run:Function)=>run({}),check:()=>events.push("check"),statfsSync:()=>({bavail:100,bsize:1}),dirname:()=>"/",nativeImageSparseAdmissionBytesV1:()=>11,withNativeCreatorClaimV1:async(_input:unknown,run:Function)=>run(claim),createNativeCreatorDirectoriesV1:async()=>{events.push("directories");},stamp:(path:string)=>({path}),observeNativeImageMountDirectoryV1:()=>({}),captureNativeFundedStageReceiptV1:(actual:unknown,path:unknown,value:unknown,check:Function)=>{expect([actual,path,value]).toEqual([request,scope.image,proof]);check();events.push("capture");if(row.fault==="receipt")throw Error("receipt refused");return {publication:{receiptSha256:"a"}};}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");
 const expected=db.query("select case when ?1='none' then 'captured' else 'refused' end outcome").get(row.fault) as {outcome:string};expect(expected.outcome).toBe(row.outcome);
 if(row.outcome==="captured")await run({},"create");else await expect(run({},"create")).rejects.toThrow();
 expect(events.indexOf("directories")).toBeLessThan(events.indexOf("stage"));expect(Boolean(scope.backing)).toBe(row.outcome==="captured");expect(Boolean(scope.staged)).toBe(row.outcome==="captured");
});

test.each(recheck)("failed image grow retains its cause and reports only a measured shortfall",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="captureNativeImageBodyCommandV1");
 if(!owner)throw Error("Native creator owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return captureNativeImageBodyCommandV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const failure=Error("/usr/bin/hdiutil resize exited with status "+row.status+" signal null"),scope={options:{filesystemBytes:row.target,maximumPhysicalBytes:row.target},directory:"/child",root:"/child/m",image:"/child/fixed.dmg",created:new Map<string,unknown>(),createAttempt:false} as Record<string,any>;
 let measurements=0,calls=0;
 const ports={scopeOf:()=>scope,accepted:(_scope:unknown,run:Function)=>run({}),check:()=>{},statfsSync:()=>({bavail:measurements++?row.available:1000,bsize:1}),dirname:()=>"/",nativeImageSparseAdmissionBytesV1:(n:number)=>n,mkdirSync:()=>{},stamp:()=>({}),observeNativeImageMountDirectoryV1:()=>({}),createNativeImageVolumeSilenceSeedV1:()=>({directory:"/seed",dispose:()=>{}}),nativeImageSeededCreateArgumentsV1:()=>[],nativeImageSparseGrowArgumentsV1:()=>["resize"],captureOwnedCommandV1:async()=>{if(calls++)throw failure;return "";},nativeImageHdiutilProgramV1:"hdiutil",limits:{maximumOutputBytes:1,maximumOutputLines:1},waitNativeImageBackingFreeV1:async()=>{},createNativeImageBackingProbeV1:()=>({}),nativeImageOwnedProbeRunnerV1:()=>{},nativeImageDetachSleepV1:()=>{},checkResourceLeaseControl:()=>{},nativeImageGrowRetryV1:async(run:Function)=>run(),existsSync:()=>false,nativeImageSparseGrowHostShortV1,refuseProcessV1:(_code:unknown,_key:unknown,_values:unknown,options:{cause:unknown})=>Object.assign(Error("host short"),options)};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));
 let result:unknown;try{await run({},"create");}catch(error){result=error;}
 if(row.short)expect(result).toMatchObject({message:"host short",cause:failure});else expect(result).toBe(failure);
});
