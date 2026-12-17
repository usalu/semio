import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-completion.json";

test.each(cases)("$case",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),names=["requireFixedRecoveredScopeV1","recheckFixedRecoveredScopeV1","withRecoveredFixedMountedReceiverV1"],nodes=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));
 if(nodes.length!==names.length)throw Error("Recovered reader owner missing");
 const js=ts.transpileModule(nodes.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return withRecoveredFixedMountedReceiverV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token={},parent={},control={},cleanup={},request={},enrollment={},observation={leaseDirectory:"/lease",filesystemBytes:10,maximumPhysicalBytes:11,dev:1,ino:2,size:3,device:4,receipt:"receipt",root:"/child/m",image:"/child/fixed.dmg"};let scope:any,closed=false;
 const receiver:any={stage:"ready",guardOwner:{},facts:{backing:{dev:1,ino:2,size:3},root:{dev:4},receipt:"receipt"}},child={root:observation.root,image:observation.image,close:async()=>{if(row.fault==="close")throw Error("close failed");closed=true;if(row.fault!=="open")receiver.stage="closed";}};receiver.image=child;
 const ports={persistentReceivers:new Set([receiver]),requireFixedRecoveredMountedRetirementV1:(...args:unknown[])=>{expect(args).toEqual([token,parent,cleanup,request,enrollment,control]);if(closed&&row.fault==="writer")throw Error("writer lost");return observation;},recheckFixedRecoveredMountedRetirementV1:async(...args:unknown[])=>{expect(args).toEqual([token,parent,cleanup,request,enrollment,control]);},withNativeOpenLifetimeV1:async(_control:unknown,run:Function)=>run(control,()=>{}),openPersistentNativeImageBodyV1:async(_input:unknown,_control:unknown,_parent:unknown,_life:unknown,_prep:unknown,_mode:unknown,_fixed:unknown,recovered:unknown)=>{scope=recovered;receiver.fixedRecovered=recovered;return child;},nativeImageBorrowerReleasedV1:()=>row.fault!=="borrowed"};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1='none' then 1 else 0 end completed").get(row.fault) as {completed:number};expect(oracle.completed).toBe(row.completed);
 const operation=()=>run(token,parent,{directory:"/child",leaseDirectory:"/lease",filesystemBytes:10,maximumPhysicalBytes:11,control},async()=>"ok",{cleanup,request,enrollment});
 if(row.completed)expect(await operation()).toBe("ok");else await expect(operation()).rejects.toThrow();expect(scope?.completed===true).toBe(!!row.completed);
});
