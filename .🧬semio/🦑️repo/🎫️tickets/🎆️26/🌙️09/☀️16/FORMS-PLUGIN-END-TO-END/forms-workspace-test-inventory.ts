/** 🧪️ Measures Forms workspace test targets or browser libraries with the native source counters. */
import {readFileSync,statSync,writeFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1,rustSourceFileCeilingV1,selectRustSourceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const [platform,output]=process.argv.slice(2);
if(!["macos","linux","windows","wasm32-wasip2"].includes(platform??""))throw Error("Explicit diagnostic platform required");
const root=process.cwd(),ticket=resolve(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END"),destination=resolve(root,output??"");
if(!destination.startsWith(resolve(ticket,"🗑️generated")+"/")&&!destination.startsWith(resolve(ticket,"🗑️generated")+"\\"))throw Error("Ticket generated output required");
const workspace=resolve(root,"✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms"),declaration=Bun.TOML.parse(readFileSync(resolve(workspace,"Cargo.toml"),"utf8")) as any,members=declaration.workspace.members as string[];
if(members.length>64)throw Error("Bounded Forms membership required");
const planText=readFileSync(resolve(ticket,"native-validation-plan.md"),"utf8"),allSelected=planText.split("## Generic UI")[0].includes("--workspace");
const selected=new Set([...planText.matchAll(/-p ([a-z0-9-]+)/g)].map(match=>match[1])),policy=JSON.parse(readFileSync(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary;
const read=async(path:string)=>{try{if(statSync(path).size>rustSourceFileCeilingV1(policy.maxSourceBytes))throw Error("Native source file ceiling exceeded");return new Uint8Array(readFileSync(path));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}};
const browser=platform==="wasm32-wasip2",arch=browser?"wasm32":platform==="macos"?"aarch64":"x86_64",family=browser?"wasm":platform==="windows"?"windows":"unix",environment=browser?"p2":platform==="macos"?"":platform==="windows"?"msvc":"gnu",vendor=platform==="macos"?"apple":platform==="windows"?"pc":"unknown";
const cfg=[...(browser?[]:["test","debug_assertions"]),family,`target_arch="${arch}"`,`target_os="${browser?"wasi":platform}"`,`target_family="${family}"`,`target_env="${environment}"`,`target_vendor="${vendor}"`,`target_pointer_width="${browser?32:64}"`,'target_endian="little"',`panic="${browser?"abort":"unwind"}"`];
const rows=[];
for(const member of members){
 const manifest=resolve(workspace,member,"Cargo.toml"),cargo=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;if(!cargo.lib)continue;
 const targets=[{name:cargo.lib.name??cargo.package.name.replaceAll("-","_"),path:cargo.lib.path??"src/lib.rs",kind:browser?"library":"test library"},...(browser?[]:(cargo.test??[]).map((test:{name:string,path?:string})=>({...test,path:test.path??`tests/${test.name}.rs`,kind:"integration test"})))];
 for(const target of targets){
  const inputs=await readRustSourceClosureV1([resolve(dirname(manifest),target.path)],root,cfg,read,{manifestDirectory:dirname(manifest),generated:()=>{throw Error("Actual compiler ownership required for generated diagnostic input");}});
  const names=inputs.filter(input=>input.kind==="source").flatMap(input=>[...selectRustSourceV1(readFileSync(resolve(root,input.path),"utf8"),cfg).matchAll(/#\[(?:\w+::)*\w*test(?:\([^)]*\))?\]\s*(?:#\[[^\]]*\]\s*)*(?:async\s+)?fn\s+(\w+)/g)].map(match=>match[1]));
  const {files,bytes,lines:activeLines,embedded}=rustSourceCountsV1(inputs);
  const withinLimits=files<=policy.maxSourceFiles&&bytes<=policy.maxSourceBytes&&activeLines<=policy.maxActiveLines&&embedded.files<=rustEmbeddedCeilingV1.files&&embedded.bytes<=rustEmbeddedCeilingV1.bytes;
  rows.push({name:cargo.package.name,manifest,target:target.name,kind:target.kind,selected:allSelected||selected.has(cargo.package.name),explicitTests:names,files,bytes,activeLines,embedded,withinLimits,features:cargo.features??{}});
 }
}
writeFileSync(destination,JSON.stringify({platform,policy,rows},null,2)+"\n");
console.log(JSON.stringify({members:members.length,targets:rows.length,omitted:rows.filter(row=>!row.selected).map(row=>row.target),violations:rows.filter(row=>!row.withinLimits).map(row=>({name:row.name,target:row.target,kind:row.kind,files:row.files,bytes:row.bytes,activeLines:row.activeLines,embedded:row.embedded}))},null,2));
