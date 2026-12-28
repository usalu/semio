import {expect,mock} from "bun:test";
const cases: [string,()=>unknown][]=[];
mock.module("bun:test",()=>({expect,test:(name:string,run:()=>unknown)=>cases.push([name,run])}));
await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/🧪️tests/🎯️native-actor-source.test.ts");
for(const [name,run] of cases){await run();console.log("PASS "+name)}
