import { strict as assert } from "node:assert";
import { readWgpuExtensionStoreCapability } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/store-capability.ts";
import cases from "./wgpu-store-capability.cases.json";
import Ajv from "ajv";
const validate=new Ajv().compile({type:"object",required:["marker"],properties:{marker:{type:"string"},configured:{type:"boolean"},error:{type:"boolean"}}});
for(const row of cases){assert(validate(row));const doc={querySelectorAll:()=>row.marker==="missing"?[]:[{getAttribute:()=>row.marker}]}; if(row.error) assert.throws(()=>readWgpuExtensionStoreCapability(doc as never)); else assert.equal(readWgpuExtensionStoreCapability(doc as never),row.configured);}
console.log("deployment capability distinguishes configured, static and invalid authority");

const root=new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/",import.meta.url);
const state=await Bun.file(new URL("🎞️frame-worker/🧵️state/🟦️.ts",root)).text();
const boot=await Bun.file(new URL("🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts",root)).text();
const host=await Bun.file(new URL("🌐️browser-host/🟦️.ts",root)).text();
const contract=await Bun.file(new URL("🚚️browser-frame-transport/📋️contract/🟦️.ts",root)).text();
assert(state.includes("export let browserExtensionStoreConfigured = true"));
assert(boot.includes("setBrowserExtensionStoreConfigured(message.extensionStoreConfigured)"));
assert(host.includes("extensionStoreConfigured: options.extensionStoreConfigured"));
assert(host.includes("if (options.extensionStoreConfigured) void watchWgpuExtensionStore"));
assert(contract.includes("readonly extensionStoreConfigured: boolean"));
console.log("Worker boot receives the host capability and static hosts skip the watcher");
