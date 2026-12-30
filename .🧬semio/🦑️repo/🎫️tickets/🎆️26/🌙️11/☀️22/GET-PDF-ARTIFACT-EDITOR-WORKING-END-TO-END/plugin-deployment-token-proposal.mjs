import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const require=createRequire(resolve("package.json")), { build }=require("vite"), Ajv=require("ajv");
const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END");
const fixture=JSON.parse(await readFile(root+"/plugin-deployment-token-cases.json","utf8")),schema=JSON.parse(await readFile(root+"/plugin-deployment-token.schema.json","utf8"));
assert.ok(new Ajv().validate(schema,fixture));
const source=resolve("🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts"), original=await readFile(source,"utf8");
const signature="export function createBundledPluginSource(registry: readonly PluginRegistryEntry[]): PluginSource {";
const boot="const bootVersion = globalThis.document === undefined ? Date.now() : Date.parse(globalThis.document.lastModified);";
const stamp="const stamp = rebuiltAt ?? bootVersion;";
assert.equal(original.split(signature).length,2); assert.equal(original.split(boot).length,2);
let changed=original.replace(signature,signature.replace("registry: readonly PluginRegistryEntry[]","registry: readonly PluginRegistryEntry[], deploymentToken?: number"));
changed=changed.replace(boot,`if (deploymentToken !== undefined && (!Number.isSafeInteger(deploymentToken) || deploymentToken < 0)) throw new Error("invalid deployment token");\n  ${boot}`);
const index=changed.indexOf("export function createBundledPluginSource"), before=changed.slice(0,index), after=changed.slice(index);
assert.equal(after.split(stamp).length,2);
changed=before+after.replace(stamp,`if (deploymentToken !== undefined && rebuiltAt !== undefined && rebuiltAt !== deploymentToken) throw new Error("deployment token mismatch");\n      const stamp = deploymentToken ?? rebuiltAt ?? bootVersion;`);
const virtual="\0token-entry", descriptor="\0token-descriptor",registry="\0token-registry";
const result=await build({configFile:false,logLevel:"silent",plugins:[{name:"ticket-source-draft",resolveId(id,importer){if(id==="virtual:token-entry")return virtual;if(importer===source&&id.includes("descriptor-admission"))return descriptor;if(importer===source&&id.includes("plugin-registry"))return registry;},load(id){if(id===virtual)return `export {createBundledPluginSource,createDevPluginSource} from ${JSON.stringify(source)}`;if(id===source)return changed;if(id===descriptor)return 'export function pluginDescriptorUrl(url){return url.split(/[?#]/u)[0].replace(/[^/]*$/, "🔣️.json")}';if(id===registry)return 'export const dependsOnToPluginDependencies = x => x';}}],build:{write:false,minify:false,target:"es2022",lib:{entry:source,formats:["es"]},rollupOptions:{external:[]}}});
const file=(Array.isArray(result)?result[0]:result).output.find(x=>x.type==="chunk");assert.ok(file);const mod=await import("data:text/javascript;base64,"+Buffer.from(file.code).toString("base64"));
const entry={pluginId:"example",moduleUrl:"/🔌️plugin-modules/example/bridge.js"};
let checks=0;globalThis.fetch=async (url,options)=>{assert.equal(options.method,"HEAD");assert.equal(options.cache,"no-store");assert.ok(String(url).endsWith("/🔣️.json"));checks++;return new Response(null,{status:200})};
const acquisition={signal:new AbortController().signal};
for(const item of fixture){if(!item.valid){assert.throws(()=>mod.createBundledPluginSource([entry],item.token));continue;} const source=mod.createBundledPluginSource([entry],item.token);const answer=await source.acquireModule("example",undefined,acquisition);const parsed=new URL(answer.moduleUrl,"https://example.test");assert.deepEqual([...parsed.searchParams.entries()],[["v",String(item.token)]]);assert.equal(answer.rebuiltAt,item.token);await assert.rejects(source.acquireModule("example",item.token===0?1:0,acquisition));}
const now=Date.now;Date.now=()=>123456;
try{const normal=await mod.createBundledPluginSource([entry]).acquireModule("example",undefined,acquisition);assert.equal(new URL(normal.moduleUrl,"https://example.test").searchParams.get("v"),"123456");const rebuilt=await mod.createBundledPluginSource([entry]).acquireModule("example",44,acquisition);assert.equal(rebuilt.rebuiltAt,44);const dev=await mod.createDevPluginSource([entry],()=>()=>{}).acquireModule("example",77,acquisition);assert.equal(dev.rebuiltAt,77);}finally{Date.now=now;}
assert.equal(checks,fixture.filter(x=>x.valid).length*2+3);console.log(JSON.stringify({fixture:fixture.length,valid:fixture.filter(x=>x.valid).length,headChecks:checks,viteInMemory:true,composition:"synthetic",status:"passed"}));
