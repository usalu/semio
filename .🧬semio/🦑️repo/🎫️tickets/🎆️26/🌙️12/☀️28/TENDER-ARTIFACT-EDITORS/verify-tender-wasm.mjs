import {transpilePluginComponentModulesAsync} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import {stripWasmDebugSectionsV1,withDebugStrippedTranspileInputV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🟦️.ts";
import { componentCoreExtentsV1, requireComponentCoreBoundsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/📏️core-bounds/🟦️.ts";
import optimizer from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🧬️schema/🔣️.json" with {type:"json"};
import { actorInputWireSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📨️actor-input-wire/🟦️.ts";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { resolve,join } from "node:path";
import {copyFileSync,statSync} from "node:fs";
import {pluginWasmOptToolV1,pluginCoreModuleFilesV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🟦️.ts";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { PLUGIN_HOST_SHIM_FILE, PLUGIN_HOST_IMPORT } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { rewriteJcoAsyncResultLiftingAt, rewriteJcoComponentFactoryAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites/🟦️.ts";

const scratch=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const component=join(root,"🌎️hub/🧩️compositions/📑️tender","🧩️component");
const binary=process.argv.slice(2).find(arg=>!arg.startsWith("--"))||join(scratch,"repo/wasm32-wasip2/debug/semio_hub_tender_component.wasm");
const stripNames=process.argv.includes("--release");
const data=stripWasmDebugSectionsV1(readFileSync(binary),stripNames);
const rawFolder=join(scratch,createHash("sha256").update(data).digest("hex").slice(0,16));
let folder=rawFolder;
let entry=join(folder,"tender.js");
const cores=componentCoreExtentsV1(data);
console.log("Linked component cores",cores);
assert.ok(cores.length);
requireComponentCoreBoundsV1(cores,process.argv.includes("--release")?optimizer.definitions.Policy.const.maximumOptimizedCoreBytes:null);
mkdirSync(folder,{recursive:true});
writeFileSync(join(folder,"package.json"),'{"type":"module"}');
const native=join(scratch,"native-transpile","debug",process.platform==="win32"?"semio-native-transpile.exe":"semio-native-transpile");
const jco=join(root,"node_modules/@bytecodealliance/jco/dist/jco.js");
if(!process.argv.includes("--reuse")) {
console.log(existsSync(native)?"Native transpile":"JCO transpile");
if(existsSync(native)){
  await transpilePluginComponentModulesAsync(binary,folder,"tender",{repoRoot:resolve(root),mode:stripNames?"release":"prototype",preview2VendorDir:"",environment:{...process.env,SEMIO_NATIVE_TRANSPILE_BIN:native}},stripNames);
}else{
await withDebugStrippedTranspileInputV1(binary,scratch,async input=>execFileSync(process.execPath,[jco,"transpile",input,"-o",folder,"--name","tender","--instantiation","async","--map","semio:framework/pure="+PLUGIN_HOST_IMPORT,"--map","semio:framework/host-async="+PLUGIN_HOST_IMPORT],{stdio:"inherit",timeout:240000}),stripNames);
rewriteJcoAsyncResultLiftingAt(entry);
rewriteJcoComponentFactoryAt(entry);
}
}
if (process.argv.includes("--optimized")) {
  folder=join(rawFolder,"optimized");
  entry=join(folder,"tender.js");
  assert.ok(readFileSync(entry).equals(readFileSync(join(rawFolder,"tender.js"))));
  for (const core of pluginCoreModuleFilesV1(rawFolder,"tender")) assert.ok(statSync(join(folder,core)).size);
} else if (process.argv.includes("--optimize")) {
  folder=join(rawFolder,"optimized");
  mkdirSync(folder,{recursive:true});
  copyFileSync(entry,join(folder,"tender.js"));
  entry=join(folder,"tender.js");
  for (const core of pluginCoreModuleFilesV1(rawFolder,"tender")){
    const input=join(rawFolder,core),output=join(folder,core);
    const bytes=statSync(input).size;
    const tool=pluginWasmOptToolV1({repoRoot:resolve(root)},bytes,"tender");
    execFileSync(tool.command,[input,...tool.args,"-o",output],{env:{...process.env,BINARYEN_CORES:"2"},stdio:"inherit",timeout:600000});
    console.log("Optimized",core,bytes,statSync(output).size);
  }
}
writeFileSync(join(folder,PLUGIN_HOST_SHIM_FILE),hostShimSource());
const extraProbes = [];
for(const name of ["open","mount"]) if(process.argv.includes("--"+name)){
  const module=await import("./guest-"+name+".mjs");
  extraProbes.push("{\n"+await module[name+"Probe"]()+"\n}");
}
const codecProbe = `
${actorInputWireSourceV1()}
let nextTurn = 1n;
function stage() {
  budget.input.operation=++nextTurn;
  component.reactor.stageActorContextBudget(budget);
}
const artifactSchema="tender.tendering";
async function request(method, operation, other={}) {
  stage();
  const admission=await component.reactor.admitActorInput(actorInputWire.encode({operation,artifactSchema,...other}));
  if (!admission.ready || admission.refusal!==undefined) throw new Error("Cannot admit "+operation+" "+String(admission.refusal));
  stage();
  try {return await component.codec[method]()} catch(e){if(e.payload?.tag==="fault")throw Error(new TextDecoder().decode(e.payload.val));throw e}
}
const hash=await request("packSchemaHash","pack-schema-hash");
if (!(hash instanceof Uint8Array) || hash.length!==32 || !hash.some(Boolean)) throw Error("No snapshot schema hash");
try {await request("genesis","genesis",{documentId:"tender-1"});throw Error("Invalid identity accepted")} catch(e){if(!String(e).includes("server-minted artifact id"))throw e}
const pair=await request("genesis","genesis",{documentId:"artifact-00000000000000000000000000000001"});
if (!pair.pack.length || !pair.spr.length) throw Error("No genesis pair");
const printed=await request("printMirror","print-mirror",{pair});
const empty={title:"",number:"",client:"",currency:"EUR",date:"",tax:0,items:[]};
if (printed.length!==2 || !printed[0].includes(JSON.stringify(empty))) throw Error("Invalid text mirror "+JSON.stringify(printed).slice(0,512));
console.error("Guest schema, genesis and mirror passed",hash.length,pair.pack.length,pair.spr.length,printed[0].length);
${extraProbes.join("\n")}
`;
const cachedProbe=PLUGIN_DESCRIPTOR_PROBE_SOURCE.replace("const component = await factory.instantiate",`
const modules = new Map();
const compiled = name => {
  if (!modules.has(name)) modules.set(name,compileCore(name));
  return modules.get(name);
};
const component = await factory.instantiate`);
const source=(extraProbes.length || process.argv.includes("--codec")) ? cachedProbe.replace('createActorHost("describe-probe", 1n)','actorHost').replace('const component = await factory.instantiate', 'const actorHost=createActorHost("describe-probe", 1n); actorHost.__bindOriginalClock(()=>process.hrtime.bigint()/1000n); const component = await factory.instantiate')+codecProbe : cachedProbe;
const probe=source.replaceAll("factory.instantiate(compileCore,", "factory.instantiate(compiled,");
const result=execFileSync(process.execPath,["--experimental-wasm-jspi","--input-type=module","-",entry],{input:"console.log=console.error;\n"+probe.replaceAll("process.argv[1]","process.argv[2]"),maxBuffer:12*1024*1024,timeout:180000,stdio:["pipe","pipe","inherit"]});
const expected=readFileSync(join(component,"🔣️.json"),"utf8");
const {pack,json}=finalizePluginDescriptor(Buffer.from(result.toString(),"base64"),JSON.parse(expected).manifest.pluginId);
assert.ok(Buffer.from(pack).equals(readFileSync(join(component,"🛂️.descriptor.semio"))),"Guest differs from installed pack");
if(json!==expected){writeFileSync(join(folder,"descriptor.json"),json);assert.deepEqual(JSON.parse(json),JSON.parse(expected));console.log("JSON key order or formatting differs")}
console.log("Guest descriptor matches both installed files",pack.byteLength,JSON.parse(json).manifest.apps.length);

if(process.argv.includes("--browser"))await (await import("./browser-wasi.mjs")).browserProbe(root,folder,probe,result.toString());
