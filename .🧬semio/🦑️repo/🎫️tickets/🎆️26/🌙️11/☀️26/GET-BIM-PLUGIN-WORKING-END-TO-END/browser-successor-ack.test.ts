import {test,expect} from "bun:test";
import {createServer} from "node:http";
import {randomBytes,timingSafeEqual} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./browser-successor-ack.schema.json" with {type:"json"};
test("private successor acknowledgment refuses forged identity and requires both custody rechecks",async()=>{
 const ajv=new Ajv({strict:true}),valid=ajv.compile(schema.definitions.Identity),identity={pid:123,sourceDigest:"a".repeat(64),owner:"agent:successor",port:6308};expect(valid(identity)).toBe(true);
 const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts")),file=readFileSync(new URL("./browser-successor-ack.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("ack.ts",file,ts.ScriptTarget.Latest,true),nodes=tree.statements.filter(n=>!ts.isImportDeclaration(n)),code=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return {withBrowserSuccessorAckV1,acknowledgeBrowserSuccessorV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,ports={createServer,randomBytes,timingSafeEqual,validateJsonSchemaSubset,schema},api=new Function(...Object.keys(ports),code)(...Object.values(ports)),db=new Database(":memory:"),abort=new AbortController();let parentChecks=0,childChecks=0;
 try{await expect(api.withBrowserSuccessorAckV1(identity,identity,abort.signal,async()=>{},async()=>{})).rejects.toThrow();const original={...identity,pid:122,port:6307,owner:"agent:original"};await api.withBrowserSuccessorAckV1(original,identity,abort.signal,async()=>{parentChecks++;},async(offer:any,ack:any)=>{
  const attempt=async(secret:string,payload:any)=>fetch(offer.endpoint,{method:"POST",headers:{"x-semio-successor":secret},body:JSON.stringify(payload)});
  expect((await attempt("0".repeat(64),identity)).status).toBe(403);
  expect((await attempt(offer.secret,{...identity,port:6309})).status).toBe(400);
  expect((await attempt(offer.secret,{...identity,extra:true})).status).toBe(400);
  await api.acknowledgeBrowserSuccessorV1(offer,identity,abort.signal,async()=>{childChecks++;});await ack;
  expect((await attempt(offer.secret,identity)).status).toBe(403);
 });expect(parentChecks).toBe(1);expect(childChecks).toBe(2);expect((db.query("select ?1 = 1 and ?2 = 2 as ok").get(parentChecks,childChecks) as any).ok).toBe(1);
 }finally{db.close();}
});

