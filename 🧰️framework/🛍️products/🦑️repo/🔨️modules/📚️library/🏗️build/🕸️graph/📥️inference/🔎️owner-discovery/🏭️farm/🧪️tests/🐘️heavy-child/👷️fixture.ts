import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {observedFs} from "../../../../../../👁️observation/🟨️.mjs";
import {repositoryBuildGraphWriterDirectoryV1} from "../../../../../../📥️inputs/💾️storage/🟨️.mjs";

export const libraryBootstrap=Promise.resolve();
export const prepareSourceAnalysesV1=()=>undefined;
export const readBuildOwnerRegistrySourceV1=(root:string)=>readFileSync(join(root,"📋️build-owners.json"),"utf8");

/** 🧾️ Exercises the optional receipt storage needed by command-source discovery. */
export function discoverBuildOwnerAdmissionFactsV1(_owner:unknown,_targets:unknown,_registry:unknown,{workspaceRoot}:Readonly<{workspaceRoot:string}>){
 const source=observedFs.readFileSync(join(workspaceRoot,"owner.txt"),"utf8");
 const directory=repositoryBuildGraphWriterDirectoryV1(workspaceRoot,"inference");
 writeFileSync(join(directory,"receipt"),source);
 return {source};
}

/** 🧪️ Opens the real child deriver with a deterministic source and receipt producer. */
export async function openDeriverV1(root:string){
 Bun.plugin({name:"owner custody fixture",setup(builder){
  builder.onLoad({filter:/📥️inference[/\\]🟨️\.mjs$/u},()=>({contents:`export {libraryBootstrap,prepareSourceAnalysesV1,readBuildOwnerRegistrySourceV1,discoverBuildOwnerAdmissionFactsV1} from ${JSON.stringify(import.meta.url)};`,loader:"js"}));
 }});
 const deriver=await import("../../👷️deriver/🟨️.mjs");
 return deriver.openDeriverV1(root);
}
