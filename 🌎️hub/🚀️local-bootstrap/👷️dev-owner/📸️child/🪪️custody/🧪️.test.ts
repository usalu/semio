import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,withScriptInvocationSignalV1} from "@semio-tech/process/routing";
import schema from "./🔣️.json";
import {requireRetainedHubChildCustodyV1} from "./🟦️.ts";

const facts={workspace:resolve("/test/workspace"),overlay:process.cwd(),sourceRoot:resolve("/test/source"),digest:"a".repeat(64)};
test("custody facts are closed and forged handles fail",()=>{
 const check=new Ajv().compile(schema);expect(check(facts)).toBe(true);expect(check({...facts,digest:"bad"})).toBe(false);expect(()=>requireRetainedHubChildCustodyV1({} as never,{} as never)).toThrow();
});

test("custody anchor exposes no forgeable writer and is shared across module copies",async()=>{
 const key=Symbol.for("semio.retainedHubChildCustody.v1"),descriptor=Object.getOwnPropertyDescriptor(globalThis,key)!;
 expect(descriptor.writable).toBe(false);expect(descriptor.configurable).toBe(false);expect(Object.isFrozen(descriptor.value)).toBe(true);
 await expect(descriptor.value.lend({},{} as never,facts,async()=>{})).rejects.toThrow();
 const other=await import("./🟦️.ts?second-copy");expect(()=>other.requireRetainedHubChildCustodyV1({} as never,{} as never)).toThrow();
});

test("issued custody expires with its scoped callback",async()=>{
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("custody.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="createRetainedHubChildCustodyRegistryV1");if(!fn)throw Error("Custody registry missing");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const {requireIssuedScriptInvocationDescendantV1}=await import("@semio-tech/process/routing"),secret={},registry=new Function("requireIssuedScriptInvocationDescendantV1","lstatSync",code+";return createRetainedHubChildCustodyRegistryV1")(requireIssuedScriptInvocationDescendantV1,lstatSync)(secret),policy={version:1 as const,owner:"custody-test",maximumElapsedMilliseconds:60000};let held:unknown;
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,{},Date.now()),async invocation=>{
  await registry.lend(secret,invocation,facts,async(custody:unknown)=>{
   held=custody;expect(registry.require(custody,invocation)).toEqual(facts);
   await withScriptInvocationSignalV1(invocation,new AbortController().signal,async descendant=>{expect(registry.require(custody,descendant)).toEqual(facts);});
   expect(()=>registry.require(custody,{} as never)).toThrow();
  });
  expect(()=>registry.require(held,invocation)).toThrow();
  await expect(registry.lend(secret,invocation,facts,async(custody:unknown)=>{held=custody;throw Error("callback failed");})).rejects.toThrow("callback failed");
  expect(()=>registry.require(held,invocation)).toThrow();
 });
});

test("separate source copies verify a genuine issued signal descendant",async()=>{
 const path=new URL("./🟦️.ts",import.meta.url),source=readFileSync(path,"utf8"),tree=ts.createSourceFile("custody.ts",source,ts.ScriptTarget.Latest,true);let rewritten=source.replaceAll("semio.retainedHubChildCustody.v1","semio.test.retainedHubChildCustody.v1");
 for(const row of tree.statements){if(!ts.isImportDeclaration(row)||!ts.isStringLiteral(row.moduleSpecifier))continue;const name=row.moduleSpecifier.text;if(name.startsWith("node:"))continue;const resolved=name.startsWith(".")?new URL(name,path).href:import.meta.resolve(name);rewritten=rewritten.replaceAll(JSON.stringify(name),JSON.stringify(resolved));}
 rewritten+="\nexport {lendRetainedHubChildCustodyV1};\n";const js=ts.transpileModule(rewritten,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
 const load=(suffix:string)=>import("data:text/javascript;base64,"+Buffer.from(js+"\n//"+suffix).toString("base64")),first=await load("first"),second=await load("second"),policy={version:1 as const,owner:"cross-copy-custody",maximumElapsedMilliseconds:60000};let held:unknown;
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,{},Date.now()),async invocation=>{
  await first.lendRetainedHubChildCustodyV1(invocation,facts,async(custody:unknown)=>{held=custody;await withScriptInvocationSignalV1(invocation,new AbortController().signal,async descendant=>{expect(second.requireRetainedHubChildCustodyV1(custody,descendant)).toEqual(facts);});});
  expect(()=>second.requireRetainedHubChildCustodyV1(held,invocation)).toThrow();
 });
});

test("the issued custody refuses replacement of its overlay directory",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"i")),overlay=join(root,"o");mkdirSync(overlay);
 try{const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("custody.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="createRetainedHubChildCustodyRegistryV1");if(!fn)throw Error("Custody registry missing");const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,{requireIssuedScriptInvocationDescendantV1}=await import("@semio-tech/process/routing"),secret={},registry=new Function("requireIssuedScriptInvocationDescendantV1","lstatSync",code+";return createRetainedHubChildCustodyRegistryV1")(requireIssuedScriptInvocationDescendantV1,lstatSync)(secret);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"overlay-replacement-test",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>registry.lend(secret,invocation,{...facts,overlay},async(custody:unknown)=>{expect(registry.require(custody,invocation).overlay).toBe(overlay);renameSync(overlay,join(root,"old"));mkdirSync(overlay);expect(()=>registry.require(custody,invocation)).toThrow("Original retained Hub overlay changed");}));
 }finally{rmSync(root,{recursive:true,force:true});}
});
