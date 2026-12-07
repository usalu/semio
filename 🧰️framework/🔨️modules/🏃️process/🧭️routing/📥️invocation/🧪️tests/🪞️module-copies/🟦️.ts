/** 🪞️ Contract: every copy of the issuing module loaded into one process (the live tree and a source snapshot served by the same resident service) shares one issuance, so a control issued by one copy is accepted by every other copy; no copy keeps issuance state of its own at module level.
 * @see ../../🏃️process/🟦️.ts */
import {expect,test} from "bun:test";
import {copyFileSync,readFileSync,rmSync} from "node:fs";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json";

const original=new URL("../../🏃️process/🟦️.ts",import.meta.url),twin=new URL("../../🏃️process/🪞️copy-"+process.pid+".ts",import.meta.url);

test("a control issued by one copy of the module is accepted by every other copy",async()=>{
 copyFileSync(fileURLToPath(original),fileURLToPath(twin));
 try{
 const copies=await Promise.all([import(original.href),import(twin.href)]) as typeof import("../../🏃️process/🟦️.ts")[];
 expect(copies[0]).not.toBe(copies[1]);
 for(const row of fixture.rows){
  const issuer=copies[row.issuer]!,checker=copies[row.checker]!;
  await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"module-copies-"+row.name,maximumElapsedMilliseconds:5000},{fixture:row.name},Date.now()),async original=>{
   await issuer.withIssuedResourceControlV1(original,"module-copies",1000,async control=>{
    expect(()=>checker.requireIssuedResourceControlV1(control),row.name).not.toThrow();
    expect(()=>checker.requireIssuedResourceControlV1({...control}),row.name).toThrow("Live Original resource control issuance required");
   });
  });
 }
 }finally{rmSync(fileURLToPath(twin),{force:true});}
});

test("the module declares its issuance tables only inside the process-wide holder",()=>{
 const source=readFileSync(new URL("../../🏃️process/🟦️.ts",import.meta.url),"utf8"),holder=source.slice(source.indexOf("const createIssuanceV1="),source.indexOf("const issuanceV1="));
 expect(holder.length).toBeGreaterThan(0);
 const outside=source.replace(holder,"");
 for(const text of fixture.forbiddenTopLevelState)expect(outside.split("\n").filter(line=>line.startsWith("const ")||line.startsWith("let ")).filter(line=>line.includes(text)),text).toEqual([]);
});
