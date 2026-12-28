import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";
import ts from "typescript";
import Ajv from "ajv";
const dir=new URL("./",import.meta.url), fixture=JSON.parse(await readFile(new URL("🧪️browser-held-package.json",dir))), fixtureSchema=JSON.parse(await readFile(new URL("🔣️browser-held-package.json",dir)));
const root="🧰️framework/🔨️modules/🎠️kernel/📇️descriptor/📦️package";
const {readPackageReceiptIdentity}=await import(pathToFileURL(resolve(root,"🟦️.ts")).href);
const identitySchema=JSON.parse(await readFile(resolve(root,"🧬️schema/🔣️.json")));
const ajv=new Ajv({strict:true});assert(ajv.validate(fixtureSchema,fixture));const validate=ajv.compile(identitySchema);
const patch=await readFile(new URL("🗑️generated/🧩️browser-held-package-identity.patch",dir),"utf8");
const lines=patch.split("\n");
const begin=lines.findIndex(line=>line.startsWith("+export function requireActivationPackageIdentity"));assert(begin>=0);
let end=begin;while(end<lines.length&&lines[end]!=="+}"&&lines[end]!==" }")end++;assert(end<lines.length);
const functionTs=lines.slice(begin,end+1).map(line=>line.slice(1)).join("\n").replace("export function", "function");
const js=ts.transpileModule(functionTs+"\nreturn requireActivationPackageIdentity;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const actual=new Function("readPackageReceiptIdentity",js)(readPackageReceiptIdentity);
for(const row of fixture.cases){let accepted;try{actual({pluginId:fixture.pluginId,packageIdentity:row.identity},fixture.held);accepted=true;}catch{accepted=false;}
 const oracle=Boolean(validate(row.identity))&&row.identity.pluginId===fixture.pluginId&&row.identity.pluginId===fixture.held.pluginId&&row.identity.packageId===fixture.held.packageId&&row.identity.componentSha256===fixture.held.componentSha256;
 assert.equal(accepted,row.expected,row.name);assert.equal(accepted,oracle,row.name);}
assert.throws(()=>actual({pluginId:fixture.pluginId},fixture.held));
console.log("staged held identity helper passes real owner reader and AJV oracle");
