import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./mixed-cleanup.json";

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="settleFixedMountedReceiverV1");if(!owner)throw Error("Mixed cleanup owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return settleFixedMountedReceiverV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const receiver={},token={},enrollment={},request={},retirement={},events:string[]=[];
 const birth={request,retirement:undefined as unknown,settle:async()=>{events.push("settle");if(row.fault==="unknown")throw Error("unknown physical identity");birth.retirement=retirement;}},scope={token,source:{enrollment},fixedParent:{disposable:birth}},fixedMountedReceivers=new WeakMap([[receiver,scope]]);
 const ports={fixedMountedReceivers,requireFixedFundedMountedParentCleanupV1:(t:unknown,r:unknown,e:unknown)=>{expect([t,r,e]).toEqual([token,receiver,enrollment]);events.push("authority");if(row.fault==="authority")throw Error("parent custody lost");},requirePersistentNativeFailedBirthRetirementV1:(owner:unknown,e:unknown,child:unknown)=>{expect([owner,e,child]).toEqual([retirement,enrollment,request]);events.push("proof");}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");
 const expected=db.query("select case when ?1='none' then 'retired' else 'retained' end outcome").get(row.fault) as {outcome:string};expect(expected.outcome).toBe(row.outcome);
 if(row.outcome==="retired")expect(await run(receiver,token,enrollment)).toBe(retirement);else await expect(run(receiver,token,enrollment)).rejects.toThrow();
 expect(events.includes("settle")).toBe(row.fault!=="authority");expect(events.includes("proof")).toBe(row.outcome==="retired");
});
