import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-recovered.json";

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRecoveredFixedMountedReceiverV1");if(!owner)throw Error("Recovered reader owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return withRecoveredFixedMountedReceiverV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const token={},parent={},control={},observation={leaseDirectory:"/lease",filesystemBytes:10,maximumPhysicalBytes:11,dev:1,ino:2,size:3,device:4,receipt:"receipt",root:"/child/m",image:"/child/fixed.dmg"};let closed=0,body=0,checks=0;
 const child={root:observation.root,image:observation.image,close:async()=>{closed++;if(row.fault==="close"||row.fault==="body-close")throw Error("close failure");}},receiver={image:child,stage:"ready",facts:{backing:{dev:1,ino:row.fault==="identity"?99:2,size:3},root:{dev:4},receipt:"receipt"}} as Record<string,any>,persistentReceivers=new Set([receiver]);
 const ports={persistentReceivers,requireFixedRecoveredMountedChildV1:(actual:unknown,p:unknown)=>{expect([actual,p]).toEqual([token,parent]);return observation;},recheckFixedRecoveredMountedChildV1:async()=>{checks++;if(row.fault==="changed"&&checks===2||row.fault==="changed-after"&&checks===3)throw Error("parent observation changed");},withNativeOpenLifetimeV1:async(_control:unknown,run:Function)=>run(control,()=>{}),openPersistentNativeImageBodyV1:async(_input:unknown,_control:unknown,_parent:unknown,_life:unknown,_prep:unknown,mode:unknown,_fixed:unknown,recovered:unknown)=>{expect(mode).toBe("mounted");receiver.fixedRecovered=recovered;return child;}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");
 const expected=db.query("select case when ?1='none' then 'accepted' else 'refused' end outcome").get(row.fault) as {outcome:string};expect(expected.outcome).toBe(row.outcome);
 const operation=()=>run(token,parent,{directory:"/child",leaseDirectory:row.fault==="lease"?"/foreign":"/lease",filesystemBytes:row.fault==="geometry"?9:10,maximumPhysicalBytes:11,control},async()=>{body++;if(row.fault==="body"||row.fault==="body-close")throw Error("body failure");return "ok";});
 if(row.outcome==="accepted")expect(await operation()).toBe("ok");else if(row.fault==="body-close"){let failure:unknown;try{await operation();}catch(error){failure=error;}expect(failure).toBeInstanceOf(AggregateError);expect((failure as AggregateError).errors.map(error=>(error as Error).message)).toEqual(["body failure","close failure"]);}else await expect(operation()).rejects.toThrow();
 expect(body).toBe(["none","body","changed-after","close","body-close"].includes(row.fault)?1:0);expect(closed).toBe(row.fault==="geometry"||row.fault==="lease"?0:1);
});


test("recovered reader refuses an unissued retirement argument",async()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRecoveredFixedMountedReceiverV1");if(!owner)throw Error("Recovered reader owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return withRecoveredFixedMountedReceiverV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,run=new Function(js)();
 await expect(run({}, {}, {}, async()=>{}, {})).rejects.toThrow("Exact recovered mounted reader arguments required");
});
