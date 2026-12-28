import {expect,mock} from "bun:test";
const cases: [string,()=>unknown][]=[];
mock.module("bun:test",()=>({expect,test:(name:string,run:()=>unknown)=>cases.push([name,run])}));
await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🧪️tests/🖼️canvas-runtime-assets/🟦️.ts");
for(const [name,run] of cases){await run();console.log("PASS "+name)}
