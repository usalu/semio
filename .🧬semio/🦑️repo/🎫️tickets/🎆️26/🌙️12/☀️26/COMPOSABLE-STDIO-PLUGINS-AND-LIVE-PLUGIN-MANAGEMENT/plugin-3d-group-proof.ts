import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import { Graph, alg } from "graphlib";
import type { PluginRegistryEntry } from "@semio-tech/framework";

const fixture=JSON.parse(await readFile(new URL("./plugin-3d-group.json",import.meta.url),"utf8")) as {
 tag:string;
 owners:{id:string;path:string;source?:string;artifact:string}[];
};
const validTag=new Ajv().compile({type:"string",maxLength:256,pattern:"^[a-z0-9]+(?:-[a-z0-9]+)*$"});
assert(validTag(fixture.tag));
const workspace=new URL("../../../../../../../",import.meta.url);
const hub=new URL("🌎️hub/🧩️compositions/",workspace);
const verifyPair=process.argv.includes("--published")
 ? (await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts",workspace).href)).verifySemanticDescriptorPairBytesV1
 : undefined;
const missing:string[]=[];
const unpublished:string[]=[];
for(const {id,path,source:sourcePath,artifact} of fixture.owners){
 const root=new URL(path+"/",hub);
 const [source,descriptorBytes]=await Promise.all([
  readFile(new URL(sourcePath??"🦀️.rs",root),"utf8"),
  readFile(new URL("🧩️component/🔣️.json",root)),
 ]);
 const descriptor=JSON.parse(descriptorBytes.toString("utf8"));
 assert.equal(descriptor.manifest.pluginId,id);
 if(verifyPair){
  try {
   const packed=await readFile(new URL("🧩️component/🛂️.descriptor.semio",root));
   assert.equal(verifyPair(descriptorBytes,packed).pluginId,id);
   assert(descriptor.manifest.tags?.includes(fixture.tag),"shared 3D tag absent");
  } catch(error) {
   unpublished.push(id+": "+(error instanceof Error?error.message:String(error)));
  }
 }
 assert(descriptor.manifest.apps.some((app:{dialect:{artifactKind:string};role:string})=>app.role==="editor"&&app.dialect.artifactKind===artifact),id+" must own the expected 3D editor");
 const body=source.split("pub fn plugin()")[1]?.split("\n}")[0];
 assert(body,id+" must have an authored plugin constructor");
 if(!body.includes(".tags(["+JSON.stringify(fixture.tag)+"])"))missing.push(id);
}
assert.deepEqual(missing,[],"3D artifact owners without the common manifest tag");
assert.deepEqual(unpublished,[],"3D artifact owners without a verified tagged descriptor pair");
const {planPluginGroupLoad,planPluginGroupUnload}=await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-plan.ts",workspace).href);
const scenario=["🎪️demonstrator","🏭️process","🪵️sourcing"];
const entries:PluginRegistryEntry[]=await Promise.all(scenario.map(async name=>{
 const path=new URL(name+"/🧩️component/🔣️.json",hub);
 const {manifest}=JSON.parse(await readFile(path,"utf8"));
 return {pluginId:manifest.pluginId,moduleUrl:"",version:manifest.version,dependencies:manifest.dependencies};
}));
const selected=entries.filter(entry=>fixture.owners.some(owner=>owner.id===entry.pluginId)).map(entry=>entry.pluginId);
assert.deepEqual(selected,["demonstrator","process"]);
const {load}=planPluginGroupLoad(entries,selected,new Set());
const graph=new Graph();
for(const entry of entries){
 graph.setNode(entry.pluginId);
 for(const dependency of entry.dependencies??[])graph.setEdge(dependency.pluginId,entry.pluginId);
}
const oracle=alg.topsort(graph);
assert.deepEqual(new Set(load),new Set(oracle));
for(const {v,w} of graph.edges())assert(load.indexOf(v)<load.indexOf(w));
assert.deepEqual(planPluginGroupUnload(entries,selected,new Set(load),new Set()),{unload:["demonstrator","process"],blocked:[]});
assert.deepEqual(planPluginGroupUnload(entries,selected,new Set(load),new Set(["demonstrator"])),{unload:[],blocked:["demonstrator","process"]});
console.log("Verified the "+(verifyPair?"published":"authored")+" 3D group for "+fixture.owners.length+" Hub plugins with a 3D editor");
