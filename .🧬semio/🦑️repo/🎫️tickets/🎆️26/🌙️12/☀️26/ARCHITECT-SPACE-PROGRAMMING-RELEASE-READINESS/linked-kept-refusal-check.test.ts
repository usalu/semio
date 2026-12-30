import {test, expect, mock} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";let captured:any,hostCalls=0,unregistered=0;
mock.module(resolve(root,"🧱️elements/🏛️ShellHost/🔗️linked-artifact-source/🟦️.ts"),()=>({createLinkedArtifactSourceV1:(port:any)=>{captured=port;return {read:async()=>new Uint8Array()};}}));
mock.module(resolve(root,"🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts"),()=>({registerLinkedArtifactSource:()=>()=>{unregistered++;}}));
mock.module(resolve(root,"🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts"),()=>({guestBlobStore:()=>({get:async()=>undefined})}));
mock.module(resolve(root,"🧱️elements/🏛️ShellHost/🗂️local-catalog/🟦️.ts"),()=>({localCatalogBindingV1:()=>({path:"fixture"})}));
mock.module(resolve(root,"🎯️targets/🧊️wgpu/🎞️frame-worker/📦️assets-and-host-io/🟦️.ts"),()=>({requestHostIo:async()=>{hostCalls++;throw new Error("must not issue host io");}}));
mock.module(resolve(root,"🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔗️linked-read/🟦️.ts"),()=>({wgpuLinkedProgramsV1:()=>[]}));
mock.module(resolve(root,"🎯️targets/🧊️wgpu/🎞️frame-worker/🧵️state/🟦️.ts"),()=>({typedMediaPlugins:new Map()}));
test("unowned kept-document lane refuses before host I/O",async()=>{
 const fixture=JSON.parse(readFileSync(new URL("./linked-kept-refusal.json",import.meta.url),"utf8"));const {installWgpuLinkedArtifacts,retireWgpuLinkedArtifacts}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🔗️linked-artifacts/🟦️.ts");
 installWgpuLinkedArtifacts();try{for(const name of ["keptDocument","readKept","drain"])await expect(captured[name]()).rejects.toThrow(fixture.error);expect(hostCalls).toBe(fixture.hostIoCalls);expect(typeof captured.openPrograms).toBe("function");expect(typeof captured.blob).toBe("function");}finally{retireWgpuLinkedArtifacts();}expect(unregistered).toBe(1);
});
